// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.budgets.Allowance as AllowanceOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Amount as AmountOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Amounts as AmountsOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Bar as BarOfBudgets
import io.cortexkit.alfonso.bridge.budgets.CannotRead as CannotReadOfBudgets
import io.cortexkit.alfonso.bridge.budgets.CheckPage as CheckPageOfBudgets
import io.cortexkit.alfonso.bridge.budgets.CheckState as CheckStateOfBudgets
import io.cortexkit.alfonso.bridge.budgets.ChosenFonso as ChosenFonsoOfBudgets
import io.cortexkit.alfonso.bridge.budgets.ChosenProject as ChosenProjectOfBudgets
import io.cortexkit.alfonso.bridge.budgets.ComputerName as ComputerNameOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Covers as CoversOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Decides as DecidesOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Difference as DifferenceOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Kind as KindOfBudgets
import io.cortexkit.alfonso.bridge.budgets.MediaRule as MediaRuleOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Note as NoteOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Outcome as OutcomeOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Page as PageOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Project as ProjectOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Reported as ReportedOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Row as RowOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Shown as ShownOfBudgets
import io.cortexkit.alfonso.bridge.budgets.SignInName as SignInNameOfBudgets
import io.cortexkit.alfonso.bridge.budgets.What as WhatOfBudgets
import io.cortexkit.alfonso.bridge.budgets.WhichComputer as WhichComputerOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Who as WhoOfBudgets
import io.cortexkit.alfonso.bridge.flat.InBudgetsAllowance as FlatInBudgetsAllowance
import io.cortexkit.alfonso.bridge.flat.InBudgetsAllowanceVariant as FlatInBudgetsAllowanceVariant
import io.cortexkit.alfonso.bridge.flat.InBudgetsAmount as FlatInBudgetsAmount
import io.cortexkit.alfonso.bridge.flat.InBudgetsAmounts as FlatInBudgetsAmounts
import io.cortexkit.alfonso.bridge.flat.InBudgetsBar as FlatInBudgetsBar
import io.cortexkit.alfonso.bridge.flat.InBudgetsCannotRead as FlatInBudgetsCannotRead
import io.cortexkit.alfonso.bridge.flat.InBudgetsCheckPage as FlatInBudgetsCheckPage
import io.cortexkit.alfonso.bridge.flat.InBudgetsCheckState as FlatInBudgetsCheckState
import io.cortexkit.alfonso.bridge.flat.InBudgetsCheckStateVariant as FlatInBudgetsCheckStateVariant
import io.cortexkit.alfonso.bridge.flat.InBudgetsChosenFonso as FlatInBudgetsChosenFonso
import io.cortexkit.alfonso.bridge.flat.InBudgetsChosenProject as FlatInBudgetsChosenProject
import io.cortexkit.alfonso.bridge.flat.InBudgetsComputerName as FlatInBudgetsComputerName
import io.cortexkit.alfonso.bridge.flat.InBudgetsCovers as FlatInBudgetsCovers
import io.cortexkit.alfonso.bridge.flat.InBudgetsCoversVariant as FlatInBudgetsCoversVariant
import io.cortexkit.alfonso.bridge.flat.InBudgetsDecides as FlatInBudgetsDecides
import io.cortexkit.alfonso.bridge.flat.InBudgetsDecidesVariant as FlatInBudgetsDecidesVariant
import io.cortexkit.alfonso.bridge.flat.InBudgetsDifference as FlatInBudgetsDifference
import io.cortexkit.alfonso.bridge.flat.InBudgetsDifferenceVariant as FlatInBudgetsDifferenceVariant
import io.cortexkit.alfonso.bridge.flat.InBudgetsKind as FlatInBudgetsKind
import io.cortexkit.alfonso.bridge.flat.InBudgetsMediaRule as FlatInBudgetsMediaRule
import io.cortexkit.alfonso.bridge.flat.InBudgetsNote as FlatInBudgetsNote
import io.cortexkit.alfonso.bridge.flat.InBudgetsNoteVariant as FlatInBudgetsNoteVariant
import io.cortexkit.alfonso.bridge.flat.InBudgetsOutcome as FlatInBudgetsOutcome
import io.cortexkit.alfonso.bridge.flat.InBudgetsOutcomeVariant as FlatInBudgetsOutcomeVariant
import io.cortexkit.alfonso.bridge.flat.InBudgetsPage as FlatInBudgetsPage
import io.cortexkit.alfonso.bridge.flat.InBudgetsProject as FlatInBudgetsProject
import io.cortexkit.alfonso.bridge.flat.InBudgetsReported as FlatInBudgetsReported
import io.cortexkit.alfonso.bridge.flat.InBudgetsReportedVariant as FlatInBudgetsReportedVariant
import io.cortexkit.alfonso.bridge.flat.InBudgetsRow as FlatInBudgetsRow
import io.cortexkit.alfonso.bridge.flat.InBudgetsShown as FlatInBudgetsShown
import io.cortexkit.alfonso.bridge.flat.InBudgetsSignInName as FlatInBudgetsSignInName
import io.cortexkit.alfonso.bridge.flat.InBudgetsWhat as FlatInBudgetsWhat
import io.cortexkit.alfonso.bridge.flat.InBudgetsWhatVariant as FlatInBudgetsWhatVariant
import io.cortexkit.alfonso.bridge.flat.InBudgetsWhichComputer as FlatInBudgetsWhichComputer
import io.cortexkit.alfonso.bridge.flat.InBudgetsWho as FlatInBudgetsWho
import io.cortexkit.alfonso.bridge.flat.InBudgetsWhoVariant as FlatInBudgetsWhoVariant
import io.cortexkit.alfonso.bridge.flat.PairOfFonsoIdAndText as FlatPairOfFonsoIdAndText

/** Each function puts one value into the buffer and returns its place there. */
internal class BudgetsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inBudgetsPage(from: PageOfBudgets): Int {
        val cannotRead = from.cannotRead?.let { inBudgetsCannotRead(it) } ?: 0
        val shown = from.shown?.let { inBudgetsShown(it) } ?: 0
        FlatInBudgetsPage.startInBudgetsPage(to)
        FlatInBudgetsPage.addCannotRead(to, cannotRead)
        FlatInBudgetsPage.addIsReading(to, from.isReading)
        FlatInBudgetsPage.addShown(to, shown)
        return FlatInBudgetsPage.endInBudgetsPage(to)
    }

    fun inBudgetsCannotRead(from: CannotReadOfBudgets): Int {
        val computer = inBudgetsComputerName(from.computer)
        FlatInBudgetsCannotRead.startInBudgetsCannotRead(to)
        FlatInBudgetsCannotRead.addWhy(to, from.why.ordinal)
        FlatInBudgetsCannotRead.addComputer(to, computer)
        FlatInBudgetsCannotRead.addComputers(to, from.computers)
        return FlatInBudgetsCannotRead.endInBudgetsCannotRead(to)
    }

    fun inBudgetsComputerName(from: ComputerNameOfBudgets): Int {
        val key = text(from.key.text)
        val name = text(from.name)
        FlatInBudgetsComputerName.startInBudgetsComputerName(to)
        FlatInBudgetsComputerName.addKey(to, key)
        FlatInBudgetsComputerName.addName(to, name)
        return FlatInBudgetsComputerName.endInBudgetsComputerName(to)
    }

    fun inBudgetsShown(from: ShownOfBudgets): Int {
        val computer = inBudgetsComputerName(from.computer)
        val rows = places(from.rows) { inBudgetsRow(it) }
        FlatInBudgetsShown.startInBudgetsShown(to)
        FlatInBudgetsShown.addComputer(to, computer)
        FlatInBudgetsShown.addReadAt(to, from.readAt)
        FlatInBudgetsShown.addReadAtSteady(to, from.readAtSteady)
        from.syncedAt?.let { present { FlatInBudgetsShown.addSyncedAt(to, it) } }
        FlatInBudgetsShown.addAnswers(to, from.answers)
        FlatInBudgetsShown.addRows(to, rows)
        from.changesAt?.let { present { FlatInBudgetsShown.addChangesAt(to, it) } }
        return FlatInBudgetsShown.endInBudgetsShown(to)
    }

    fun inBudgetsRow(from: RowOfBudgets): Int {
        val key = text(from.key.text)
        val what = inBudgetsWhat(from.what)
        val amounts = from.amounts?.let { inBudgetsAmounts(it) } ?: 0
        val notes = places(from.notes) { inBudgetsNote(it) }
        FlatInBudgetsRow.startInBudgetsRow(to)
        FlatInBudgetsRow.addKey(to, key)
        FlatInBudgetsRow.addSection(to, from.section.ordinal)
        FlatInBudgetsRow.addWhat(to, what)
        FlatInBudgetsRow.addAmounts(to, amounts)
        FlatInBudgetsRow.addNotes(to, notes)
        return FlatInBudgetsRow.endInBudgetsRow(to)
    }

    fun inBudgetsWhat(from: WhatOfBudgets): Int = when (from) {
        is WhatOfBudgets.About -> {
            val timeZone = text(from.timeZone)
            val differ = places(from.differ) { inBudgetsWhichComputer(it) }
            FlatInBudgetsWhat.startInBudgetsWhat(to)
            FlatInBudgetsWhat.addVariant(to, FlatInBudgetsWhatVariant.About)
            FlatInBudgetsWhat.addTimeZone(to, timeZone)
            FlatInBudgetsWhat.addNoLimits(to, from.noLimits)
            FlatInBudgetsWhat.addDiffer(to, differ)
            FlatInBudgetsWhat.endInBudgetsWhat(to)
        }
        is WhatOfBudgets.Uncounted -> {
            val credential = text(from.credential)
            val name = from.name?.let { inBudgetsSignInName(it) } ?: 0
            FlatInBudgetsWhat.startInBudgetsWhat(to)
            FlatInBudgetsWhat.addVariant(to, FlatInBudgetsWhatVariant.Uncounted)
            FlatInBudgetsWhat.addCredential(to, credential)
            FlatInBudgetsWhat.addName(to, name)
            FlatInBudgetsWhat.addCalls(to, from.calls)
            FlatInBudgetsWhat.endInBudgetsWhat(to)
        }
        WhatOfBudgets.Overall -> {
            FlatInBudgetsWhat.startInBudgetsWhat(to)
            FlatInBudgetsWhat.addVariant(to, FlatInBudgetsWhatVariant.Overall)
            FlatInBudgetsWhat.endInBudgetsWhat(to)
        }
        is WhatOfBudgets.Computer -> {
            val computer = inBudgetsWhichComputer(from.computer)
            val report = inBudgetsReported(from.report)
            val differs = places(from.differs) { inBudgetsDifference(it) }
            FlatInBudgetsWhat.startInBudgetsWhat(to)
            FlatInBudgetsWhat.addVariant(to, FlatInBudgetsWhatVariant.Computer)
            FlatInBudgetsWhat.addComputer(to, computer)
            FlatInBudgetsWhat.addReport(to, report)
            FlatInBudgetsWhat.addDiffers(to, differs)
            FlatInBudgetsWhat.endInBudgetsWhat(to)
        }
        WhatOfBudgets.EveryFonso -> {
            FlatInBudgetsWhat.startInBudgetsWhat(to)
            FlatInBudgetsWhat.addVariant(to, FlatInBudgetsWhatVariant.EveryFonso)
            FlatInBudgetsWhat.endInBudgetsWhat(to)
        }
        is WhatOfBudgets.Fonso -> {
            val id = text(from.id.text)
            val fonsoName = from.name?.let { text(it) } ?: 0
            FlatInBudgetsWhat.startInBudgetsWhat(to)
            FlatInBudgetsWhat.addVariant(to, FlatInBudgetsWhatVariant.Fonso)
            FlatInBudgetsWhat.addId(to, id)
            FlatInBudgetsWhat.addFonsoName(to, fonsoName)
            FlatInBudgetsWhat.addOwnLimits(to, from.ownLimits)
            FlatInBudgetsWhat.addFolded(to, from.folded)
            FlatInBudgetsWhat.endInBudgetsWhat(to)
        }
        is WhatOfBudgets.Project -> {
            val projectName = from.name?.let { text(it) } ?: 0
            val workspace = from.workspace?.let { text(it) } ?: 0
            FlatInBudgetsWhat.startInBudgetsWhat(to)
            FlatInBudgetsWhat.addVariant(to, FlatInBudgetsWhatVariant.Project)
            FlatInBudgetsWhat.addProjectName(to, projectName)
            FlatInBudgetsWhat.addWorkspace(to, workspace)
            FlatInBudgetsWhat.addFolded(to, from.folded)
            FlatInBudgetsWhat.endInBudgetsWhat(to)
        }
        is WhatOfBudgets.SignIn -> {
            val name = from.name?.let { inBudgetsSignInName(it) } ?: 0
            FlatInBudgetsWhat.startInBudgetsWhat(to)
            FlatInBudgetsWhat.addVariant(to, FlatInBudgetsWhatVariant.SignIn)
            FlatInBudgetsWhat.addName(to, name)
            FlatInBudgetsWhat.addFolded(to, from.folded)
            FlatInBudgetsWhat.endInBudgetsWhat(to)
        }
        is WhatOfBudgets.More -> {
            FlatInBudgetsWhat.startInBudgetsWhat(to)
            FlatInBudgetsWhat.addVariant(to, FlatInBudgetsWhatVariant.More)
            FlatInBudgetsWhat.addList(to, from.list.ordinal)
            FlatInBudgetsWhat.addCount(to, from.count)
            FlatInBudgetsWhat.addIsOpen(to, from.isOpen)
            FlatInBudgetsWhat.endInBudgetsWhat(to)
        }
        is WhatOfBudgets.AboutMedia -> {
            FlatInBudgetsWhat.startInBudgetsWhat(to)
            FlatInBudgetsWhat.addVariant(to, FlatInBudgetsWhatVariant.AboutMedia)
            from.acrossComputers?.let { present { FlatInBudgetsWhat.addAcrossComputers(to, it) } }
            FlatInBudgetsWhat.addUnreadable(to, from.unreadable)
            FlatInBudgetsWhat.addIsUnreadable(to, from.isUnreadable)
            FlatInBudgetsWhat.endInBudgetsWhat(to)
        }
        WhatOfBudgets.NoMediaRule -> {
            FlatInBudgetsWhat.startInBudgetsWhat(to)
            FlatInBudgetsWhat.addVariant(to, FlatInBudgetsWhatVariant.NoMediaRule)
            FlatInBudgetsWhat.endInBudgetsWhat(to)
        }
        is WhatOfBudgets.MediaRule -> {
            val mediaRule = inBudgetsMediaRule(from.mediaRule)
            FlatInBudgetsWhat.startInBudgetsWhat(to)
            FlatInBudgetsWhat.addVariant(to, FlatInBudgetsWhatVariant.MediaRule)
            FlatInBudgetsWhat.addMediaRule(to, mediaRule)
            FlatInBudgetsWhat.endInBudgetsWhat(to)
        }
        is WhatOfBudgets.AtLimit -> {
            FlatInBudgetsWhat.startInBudgetsWhat(to)
            FlatInBudgetsWhat.addVariant(to, FlatInBudgetsWhatVariant.AtLimit)
            FlatInBudgetsWhat.addAtLimit(to, from.atLimit.ordinal)
            FlatInBudgetsWhat.endInBudgetsWhat(to)
        }
        is WhatOfBudgets.WhenUnreachable -> {
            FlatInBudgetsWhat.startInBudgetsWhat(to)
            FlatInBudgetsWhat.addVariant(to, FlatInBudgetsWhatVariant.WhenUnreachable)
            FlatInBudgetsWhat.addDoes(to, from.does.ordinal)
            FlatInBudgetsWhat.addMediaGoesOn(to, from.mediaGoesOn)
            FlatInBudgetsWhat.endInBudgetsWhat(to)
        }
        is WhatOfBudgets.Reached -> {
            val whose = inBudgetsWho(from.whose)
            val outcome = inBudgetsOutcome(from.outcome)
            FlatInBudgetsWhat.startInBudgetsWhat(to)
            FlatInBudgetsWhat.addVariant(to, FlatInBudgetsWhatVariant.Reached)
            FlatInBudgetsWhat.addWhose(to, whose)
            FlatInBudgetsWhat.addSpan(to, from.span.ordinal)
            FlatInBudgetsWhat.addLimit(to, from.limit)
            FlatInBudgetsWhat.addAt(to, from.at)
            FlatInBudgetsWhat.addOutcome(to, outcome)
            FlatInBudgetsWhat.endInBudgetsWhat(to)
        }
    }

    fun inBudgetsWhichComputer(from: WhichComputerOfBudgets): Int {
        val paired = from.paired?.let { inBudgetsComputerName(it) } ?: 0
        val reported = from.reported?.let { text(it) } ?: 0
        FlatInBudgetsWhichComputer.startInBudgetsWhichComputer(to)
        FlatInBudgetsWhichComputer.addPaired(to, paired)
        FlatInBudgetsWhichComputer.addReported(to, reported)
        return FlatInBudgetsWhichComputer.endInBudgetsWhichComputer(to)
    }

    fun inBudgetsSignInName(from: SignInNameOfBudgets): Int {
        val provider = text(from.provider)
        val name = text(from.name)
        val label = from.label?.let { text(it) } ?: 0
        FlatInBudgetsSignInName.startInBudgetsSignInName(to)
        FlatInBudgetsSignInName.addProvider(to, provider)
        FlatInBudgetsSignInName.addName(to, name)
        FlatInBudgetsSignInName.addLabel(to, label)
        return FlatInBudgetsSignInName.endInBudgetsSignInName(to)
    }

    fun inBudgetsReported(from: ReportedOfBudgets): Int = when (from) {
        ReportedOfBudgets.NotSynced -> {
            FlatInBudgetsReported.startInBudgetsReported(to)
            FlatInBudgetsReported.addVariant(to, FlatInBudgetsReportedVariant.NotSynced)
            FlatInBudgetsReported.endInBudgetsReported(to)
        }
        is ReportedOfBudgets.At -> {
            FlatInBudgetsReported.startInBudgetsReported(to)
            FlatInBudgetsReported.addVariant(to, FlatInBudgetsReportedVariant.At)
            FlatInBudgetsReported.addAt(to, from.at)
            FlatInBudgetsReported.endInBudgetsReported(to)
        }
        is ReportedOfBudgets.OutOfDate -> {
            FlatInBudgetsReported.startInBudgetsReported(to)
            FlatInBudgetsReported.addVariant(to, FlatInBudgetsReportedVariant.OutOfDate)
            FlatInBudgetsReported.addAt(to, from.at)
            FlatInBudgetsReported.endInBudgetsReported(to)
        }
        ReportedOfBudgets.Nothing -> {
            FlatInBudgetsReported.startInBudgetsReported(to)
            FlatInBudgetsReported.addVariant(to, FlatInBudgetsReportedVariant.Nothing)
            FlatInBudgetsReported.endInBudgetsReported(to)
        }
    }

    fun inBudgetsDifference(from: DifferenceOfBudgets): Int = when (from) {
        DifferenceOfBudgets.Limits -> {
            FlatInBudgetsDifference.startInBudgetsDifference(to)
            FlatInBudgetsDifference.addVariant(to, FlatInBudgetsDifferenceVariant.Limits)
            FlatInBudgetsDifference.endInBudgetsDifference(to)
        }
        is DifferenceOfBudgets.AtLimit -> {
            FlatInBudgetsDifference.startInBudgetsDifference(to)
            FlatInBudgetsDifference.addVariant(to, FlatInBudgetsDifferenceVariant.AtLimit)
            FlatInBudgetsDifference.addHere(to, from.here.ordinal)
            FlatInBudgetsDifference.addThere(to, from.there.ordinal)
            FlatInBudgetsDifference.endInBudgetsDifference(to)
        }
        is DifferenceOfBudgets.WhenUnreachable -> {
            FlatInBudgetsDifference.startInBudgetsDifference(to)
            FlatInBudgetsDifference.addVariant(to, FlatInBudgetsDifferenceVariant.WhenUnreachable)
            FlatInBudgetsDifference.addWhenUnreachableHere(to, from.here.ordinal)
            FlatInBudgetsDifference.addWhenUnreachableThere(to, from.there.ordinal)
            FlatInBudgetsDifference.endInBudgetsDifference(to)
        }
        is DifferenceOfBudgets.TimeZone -> {
            val timeZoneHere = text(from.here)
            val timeZoneThere = text(from.there)
            FlatInBudgetsDifference.startInBudgetsDifference(to)
            FlatInBudgetsDifference.addVariant(to, FlatInBudgetsDifferenceVariant.TimeZone)
            FlatInBudgetsDifference.addTimeZoneHere(to, timeZoneHere)
            FlatInBudgetsDifference.addTimeZoneThere(to, timeZoneThere)
            FlatInBudgetsDifference.endInBudgetsDifference(to)
        }
        DifferenceOfBudgets.Something -> {
            FlatInBudgetsDifference.startInBudgetsDifference(to)
            FlatInBudgetsDifference.addVariant(to, FlatInBudgetsDifferenceVariant.Something)
            FlatInBudgetsDifference.endInBudgetsDifference(to)
        }
    }

    fun inBudgetsMediaRule(from: MediaRuleOfBudgets): Int {
        val who = inBudgetsWho(from.who)
        val covers = inBudgetsCovers(from.covers)
        val allowance = inBudgetsAllowance(from.allowance)
        FlatInBudgetsMediaRule.startInBudgetsMediaRule(to)
        FlatInBudgetsMediaRule.addWho(to, who)
        FlatInBudgetsMediaRule.addCovers(to, covers)
        FlatInBudgetsMediaRule.addAllowance(to, allowance)
        return FlatInBudgetsMediaRule.endInBudgetsMediaRule(to)
    }

    fun inBudgetsWho(from: WhoOfBudgets): Int = when (from) {
        WhoOfBudgets.Everyone -> {
            FlatInBudgetsWho.startInBudgetsWho(to)
            FlatInBudgetsWho.addVariant(to, FlatInBudgetsWhoVariant.Everyone)
            FlatInBudgetsWho.endInBudgetsWho(to)
        }
        is WhoOfBudgets.Fonso -> {
            val id = from.id?.let { text(it.text) } ?: 0
            val name = from.name?.let { text(it) } ?: 0
            FlatInBudgetsWho.startInBudgetsWho(to)
            FlatInBudgetsWho.addVariant(to, FlatInBudgetsWhoVariant.Fonso)
            FlatInBudgetsWho.addId(to, id)
            FlatInBudgetsWho.addName(to, name)
            FlatInBudgetsWho.endInBudgetsWho(to)
        }
        is WhoOfBudgets.Project -> {
            val name = from.name?.let { text(it) } ?: 0
            FlatInBudgetsWho.startInBudgetsWho(to)
            FlatInBudgetsWho.addVariant(to, FlatInBudgetsWhoVariant.Project)
            FlatInBudgetsWho.addName(to, name)
            FlatInBudgetsWho.endInBudgetsWho(to)
        }
        is WhoOfBudgets.Workspace -> {
            val name = from.name?.let { text(it) } ?: 0
            FlatInBudgetsWho.startInBudgetsWho(to)
            FlatInBudgetsWho.addVariant(to, FlatInBudgetsWhoVariant.Workspace)
            FlatInBudgetsWho.addName(to, name)
            FlatInBudgetsWho.endInBudgetsWho(to)
        }
        is WhoOfBudgets.SignIn -> {
            val signInName = from.name?.let { inBudgetsSignInName(it) } ?: 0
            FlatInBudgetsWho.startInBudgetsWho(to)
            FlatInBudgetsWho.addVariant(to, FlatInBudgetsWhoVariant.SignIn)
            FlatInBudgetsWho.addSignInName(to, signInName)
            FlatInBudgetsWho.endInBudgetsWho(to)
        }
        WhoOfBudgets.Some -> {
            FlatInBudgetsWho.startInBudgetsWho(to)
            FlatInBudgetsWho.addVariant(to, FlatInBudgetsWhoVariant.Some)
            FlatInBudgetsWho.endInBudgetsWho(to)
        }
    }

    fun inBudgetsCovers(from: CoversOfBudgets): Int = when (from) {
        CoversOfBudgets.Everything -> {
            FlatInBudgetsCovers.startInBudgetsCovers(to)
            FlatInBudgetsCovers.addVariant(to, FlatInBudgetsCoversVariant.Everything)
            FlatInBudgetsCovers.endInBudgetsCovers(to)
        }
        is CoversOfBudgets.Only -> {
            FlatInBudgetsCovers.startInBudgetsCovers(to)
            FlatInBudgetsCovers.addVariant(to, FlatInBudgetsCoversVariant.Only)
            FlatInBudgetsCovers.addMedia(to, from.media.ordinal)
            FlatInBudgetsCovers.endInBudgetsCovers(to)
        }
        CoversOfBudgets.Other -> {
            FlatInBudgetsCovers.startInBudgetsCovers(to)
            FlatInBudgetsCovers.addVariant(to, FlatInBudgetsCoversVariant.Other)
            FlatInBudgetsCovers.endInBudgetsCovers(to)
        }
    }

    fun inBudgetsAllowance(from: AllowanceOfBudgets): Int = when (from) {
        AllowanceOfBudgets.AsksEveryTime -> {
            FlatInBudgetsAllowance.startInBudgetsAllowance(to)
            FlatInBudgetsAllowance.addVariant(to, FlatInBudgetsAllowanceVariant.AsksEveryTime)
            FlatInBudgetsAllowance.endInBudgetsAllowance(to)
        }
        is AllowanceOfBudgets.Limit -> {
            FlatInBudgetsAllowance.startInBudgetsAllowance(to)
            FlatInBudgetsAllowance.addVariant(to, FlatInBudgetsAllowanceVariant.Limit)
            FlatInBudgetsAllowance.addLimit(to, from.limit)
            FlatInBudgetsAllowance.addPer(to, from.per.ordinal)
            from.left?.let { present { FlatInBudgetsAllowance.addLeft(to, it) } }
            FlatInBudgetsAllowance.endInBudgetsAllowance(to)
        }
        AllowanceOfBudgets.Unreadable -> {
            FlatInBudgetsAllowance.startInBudgetsAllowance(to)
            FlatInBudgetsAllowance.addVariant(to, FlatInBudgetsAllowanceVariant.Unreadable)
            FlatInBudgetsAllowance.endInBudgetsAllowance(to)
        }
    }

    fun inBudgetsOutcome(from: OutcomeOfBudgets): Int = when (from) {
        OutcomeOfBudgets.Refused -> {
            FlatInBudgetsOutcome.startInBudgetsOutcome(to)
            FlatInBudgetsOutcome.addVariant(to, FlatInBudgetsOutcomeVariant.Refused)
            FlatInBudgetsOutcome.endInBudgetsOutcome(to)
        }
        OutcomeOfBudgets.AskedFirst -> {
            FlatInBudgetsOutcome.startInBudgetsOutcome(to)
            FlatInBudgetsOutcome.addVariant(to, FlatInBudgetsOutcomeVariant.AskedFirst)
            FlatInBudgetsOutcome.endInBudgetsOutcome(to)
        }
        is OutcomeOfBudgets.Waits -> {
            val computer = text(from.computer.text)
            val card = text(from.card)
            FlatInBudgetsOutcome.startInBudgetsOutcome(to)
            FlatInBudgetsOutcome.addVariant(to, FlatInBudgetsOutcomeVariant.Waits)
            FlatInBudgetsOutcome.addComputer(to, computer)
            FlatInBudgetsOutcome.addCard(to, card)
            FlatInBudgetsOutcome.endInBudgetsOutcome(to)
        }
    }

    fun inBudgetsAmounts(from: AmountsOfBudgets): Int {
        val today = inBudgetsAmount(from.today)
        val month = inBudgetsAmount(from.month)
        FlatInBudgetsAmounts.startInBudgetsAmounts(to)
        FlatInBudgetsAmounts.addToday(to, today)
        FlatInBudgetsAmounts.addMonth(to, month)
        from.mark?.let { present { FlatInBudgetsAmounts.addMark(to, it.ordinal) } }
        return FlatInBudgetsAmounts.endInBudgetsAmounts(to)
    }

    fun inBudgetsAmount(from: AmountOfBudgets): Int {
        val bar = from.bar?.let { inBudgetsBar(it) } ?: 0
        FlatInBudgetsAmount.startInBudgetsAmount(to)
        from.spent?.let { present { FlatInBudgetsAmount.addSpent(to, it) } }
        from.limit?.let { present { FlatInBudgetsAmount.addLimit(to, it) } }
        FlatInBudgetsAmount.addReached(to, from.reached)
        FlatInBudgetsAmount.addBar(to, bar)
        return FlatInBudgetsAmount.endInBudgetsAmount(to)
    }

    fun inBudgetsBar(from: BarOfBudgets): Int {
        FlatInBudgetsBar.startInBudgetsBar(to)
        FlatInBudgetsBar.addFilled(to, from.filled)
        FlatInBudgetsBar.addTone(to, from.tone.ordinal)
        return FlatInBudgetsBar.endInBudgetsBar(to)
    }

    fun inBudgetsNote(from: NoteOfBudgets): Int = when (from) {
        is NoteOfBudgets.HeldToday -> {
            FlatInBudgetsNote.startInBudgetsNote(to)
            FlatInBudgetsNote.addVariant(to, FlatInBudgetsNoteVariant.HeldToday)
            FlatInBudgetsNote.addNanoUsd(to, from.nanoUsd)
            FlatInBudgetsNote.endInBudgetsNote(to)
        }
        is NoteOfBudgets.NotPriced -> {
            FlatInBudgetsNote.startInBudgetsNote(to)
            FlatInBudgetsNote.addVariant(to, FlatInBudgetsNoteVariant.NotPriced)
            FlatInBudgetsNote.addCalls(to, from.calls)
            FlatInBudgetsNote.endInBudgetsNote(to)
        }
        is NoteOfBudgets.Parts -> {
            FlatInBudgetsNote.startInBudgetsNote(to)
            FlatInBudgetsNote.addVariant(to, FlatInBudgetsNoteVariant.Parts)
            FlatInBudgetsNote.addOf(to, from.of.ordinal)
            FlatInBudgetsNote.addCharged(to, from.charged)
            FlatInBudgetsNote.addHeld(to, from.held)
            FlatInBudgetsNote.addEstimated(to, from.estimated)
            FlatInBudgetsNote.endInBudgetsNote(to)
        }
        is NoteOfBudgets.CountsOnlyFor -> {
            FlatInBudgetsNote.startInBudgetsNote(to)
            FlatInBudgetsNote.addVariant(to, FlatInBudgetsNoteVariant.CountsOnlyFor)
            FlatInBudgetsNote.addSpan(to, from.span.ordinal)
            FlatInBudgetsNote.endInBudgetsNote(to)
        }
        NoteOfBudgets.CountsForNothing -> {
            FlatInBudgetsNote.startInBudgetsNote(to)
            FlatInBudgetsNote.addVariant(to, FlatInBudgetsNoteVariant.CountsForNothing)
            FlatInBudgetsNote.endInBudgetsNote(to)
        }
        NoteOfBudgets.IncludesLastReport -> {
            FlatInBudgetsNote.startInBudgetsNote(to)
            FlatInBudgetsNote.addVariant(to, FlatInBudgetsNoteVariant.IncludesLastReport)
            FlatInBudgetsNote.endInBudgetsNote(to)
        }
    }

    fun inBudgetsCheckPage(from: CheckPageOfBudgets): Int {
        val computer = from.computer?.let { inBudgetsComputerName(it) } ?: 0
        val fonso = from.fonso?.let { inBudgetsChosenFonso(it) } ?: 0
        val project = from.project?.let { inBudgetsChosenProject(it) } ?: 0
        val fonsos = places(from.fonsos) { pairOfFonsoIdAndText(it) }
        val projects = places(from.projects) { inBudgetsProject(it) }
        val state = inBudgetsCheckState(from.state)
        FlatInBudgetsCheckPage.startInBudgetsCheckPage(to)
        FlatInBudgetsCheckPage.addComputer(to, computer)
        FlatInBudgetsCheckPage.addFonso(to, fonso)
        FlatInBudgetsCheckPage.addProject(to, project)
        FlatInBudgetsCheckPage.addFonsos(to, fonsos)
        FlatInBudgetsCheckPage.addProjects(to, projects)
        FlatInBudgetsCheckPage.addState(to, state)
        return FlatInBudgetsCheckPage.endInBudgetsCheckPage(to)
    }

    fun inBudgetsChosenFonso(from: ChosenFonsoOfBudgets): Int {
        val id = text(from.id.text)
        val name = from.name?.let { text(it) } ?: 0
        FlatInBudgetsChosenFonso.startInBudgetsChosenFonso(to)
        FlatInBudgetsChosenFonso.addId(to, id)
        FlatInBudgetsChosenFonso.addName(to, name)
        return FlatInBudgetsChosenFonso.endInBudgetsChosenFonso(to)
    }

    fun inBudgetsChosenProject(from: ChosenProjectOfBudgets): Int {
        val id = text(from.id)
        val name = from.name?.let { text(it) } ?: 0
        FlatInBudgetsChosenProject.startInBudgetsChosenProject(to)
        FlatInBudgetsChosenProject.addId(to, id)
        FlatInBudgetsChosenProject.addName(to, name)
        return FlatInBudgetsChosenProject.endInBudgetsChosenProject(to)
    }

    fun inBudgetsProject(from: ProjectOfBudgets): Int {
        val id = text(from.id)
        val name = text(from.name)
        val workspace = from.workspace?.let { text(it) } ?: 0
        FlatInBudgetsProject.startInBudgetsProject(to)
        FlatInBudgetsProject.addId(to, id)
        FlatInBudgetsProject.addName(to, name)
        FlatInBudgetsProject.addWorkspace(to, workspace)
        return FlatInBudgetsProject.endInBudgetsProject(to)
    }

    fun inBudgetsCheckState(from: CheckStateOfBudgets): Int = when (from) {
        CheckStateOfBudgets.NoComputer -> {
            FlatInBudgetsCheckState.startInBudgetsCheckState(to)
            FlatInBudgetsCheckState.addVariant(to, FlatInBudgetsCheckStateVariant.NoComputer)
            FlatInBudgetsCheckState.endInBudgetsCheckState(to)
        }
        CheckStateOfBudgets.NoFonsos -> {
            FlatInBudgetsCheckState.startInBudgetsCheckState(to)
            FlatInBudgetsCheckState.addVariant(to, FlatInBudgetsCheckStateVariant.NoFonsos)
            FlatInBudgetsCheckState.endInBudgetsCheckState(to)
        }
        CheckStateOfBudgets.NotChosen -> {
            FlatInBudgetsCheckState.startInBudgetsCheckState(to)
            FlatInBudgetsCheckState.addVariant(to, FlatInBudgetsCheckStateVariant.NotChosen)
            FlatInBudgetsCheckState.endInBudgetsCheckState(to)
        }
        CheckStateOfBudgets.Checking -> {
            FlatInBudgetsCheckState.startInBudgetsCheckState(to)
            FlatInBudgetsCheckState.addVariant(to, FlatInBudgetsCheckStateVariant.Checking)
            FlatInBudgetsCheckState.endInBudgetsCheckState(to)
        }
        CheckStateOfBudgets.Unreadable -> {
            FlatInBudgetsCheckState.startInBudgetsCheckState(to)
            FlatInBudgetsCheckState.addVariant(to, FlatInBudgetsCheckStateVariant.Unreadable)
            FlatInBudgetsCheckState.endInBudgetsCheckState(to)
        }
        is CheckStateOfBudgets.CannotRead -> {
            FlatInBudgetsCheckState.startInBudgetsCheckState(to)
            FlatInBudgetsCheckState.addVariant(to, FlatInBudgetsCheckStateVariant.CannotRead)
            FlatInBudgetsCheckState.addWhy(to, from.why.ordinal)
            FlatInBudgetsCheckState.endInBudgetsCheckState(to)
        }
        is CheckStateOfBudgets.Checked -> {
            val kinds = places(from.kinds) { inBudgetsKind(it) }
            FlatInBudgetsCheckState.startInBudgetsCheckState(to)
            FlatInBudgetsCheckState.addVariant(to, FlatInBudgetsCheckStateVariant.Checked)
            FlatInBudgetsCheckState.addAt(to, from.at)
            FlatInBudgetsCheckState.addKinds(to, kinds)
            FlatInBudgetsCheckState.endInBudgetsCheckState(to)
        }
    }

    fun inBudgetsKind(from: KindOfBudgets): Int {
        val decides = inBudgetsDecides(from.decides)
        val also = places(from.also) { inBudgetsMediaRule(it) }
        FlatInBudgetsKind.startInBudgetsKind(to)
        FlatInBudgetsKind.addMedia(to, from.media.ordinal)
        FlatInBudgetsKind.addDecides(to, decides)
        FlatInBudgetsKind.addAlso(to, also)
        FlatInBudgetsKind.addUnreadable(to, from.unreadable)
        return FlatInBudgetsKind.endInBudgetsKind(to)
    }

    fun inBudgetsDecides(from: DecidesOfBudgets): Int = when (from) {
        DecidesOfBudgets.Nothing -> {
            FlatInBudgetsDecides.startInBudgetsDecides(to)
            FlatInBudgetsDecides.addVariant(to, FlatInBudgetsDecidesVariant.Nothing)
            FlatInBudgetsDecides.endInBudgetsDecides(to)
        }
        is DecidesOfBudgets.Rule -> {
            val mediaRule = inBudgetsMediaRule(from.mediaRule)
            FlatInBudgetsDecides.startInBudgetsDecides(to)
            FlatInBudgetsDecides.addVariant(to, FlatInBudgetsDecidesVariant.Rule)
            FlatInBudgetsDecides.addMediaRule(to, mediaRule)
            FlatInBudgetsDecides.endInBudgetsDecides(to)
        }
        DecidesOfBudgets.SomeRuleThatAsks -> {
            FlatInBudgetsDecides.startInBudgetsDecides(to)
            FlatInBudgetsDecides.addVariant(to, FlatInBudgetsDecidesVariant.SomeRuleThatAsks)
            FlatInBudgetsDecides.endInBudgetsDecides(to)
        }
        DecidesOfBudgets.Unreadable -> {
            FlatInBudgetsDecides.startInBudgetsDecides(to)
            FlatInBudgetsDecides.addVariant(to, FlatInBudgetsDecidesVariant.Unreadable)
            FlatInBudgetsDecides.endInBudgetsDecides(to)
        }
    }

    private fun pairOfFonsoIdAndText(from: Pair<FonsoId, String>): Int {
        val first = text(from.first.text)
        val second = text(from.second)
        FlatPairOfFonsoIdAndText.startPairOfFonsoIdAndText(to)
        FlatPairOfFonsoIdAndText.addFirst(to, first)
        FlatPairOfFonsoIdAndText.addSecond(to, second)
        return FlatPairOfFonsoIdAndText.endPairOfFonsoIdAndText(to)
    }
}
