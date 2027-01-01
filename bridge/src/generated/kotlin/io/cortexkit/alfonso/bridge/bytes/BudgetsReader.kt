// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.budgets.Allowance as AllowanceOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Amount as AmountOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Amounts as AmountsOfBudgets
import io.cortexkit.alfonso.bridge.budgets.AtLimit as AtLimitOfBudgets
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
import io.cortexkit.alfonso.bridge.budgets.Media as MediaOfBudgets
import io.cortexkit.alfonso.bridge.budgets.MediaRule as MediaRuleOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Note as NoteOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Outcome as OutcomeOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Page as PageOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Per as PerOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Project as ProjectOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Reported as ReportedOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Row as RowOfBudgets
import io.cortexkit.alfonso.bridge.budgets.RowKey as RowKeyOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Section as SectionOfBudgets
import io.cortexkit.alfonso.bridge.budgets.ShortList as ShortListOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Shown as ShownOfBudgets
import io.cortexkit.alfonso.bridge.budgets.SignInName as SignInNameOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Span as SpanOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Tone as ToneOfBudgets
import io.cortexkit.alfonso.bridge.budgets.What as WhatOfBudgets
import io.cortexkit.alfonso.bridge.budgets.WhenUnreachable as WhenUnreachableOfBudgets
import io.cortexkit.alfonso.bridge.budgets.WhichComputer as WhichComputerOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Who as WhoOfBudgets
import io.cortexkit.alfonso.bridge.budgets.Why as WhyOfBudgets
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

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class BudgetsReader(private val all: DownReader) {
    private val inBudgetsAmountBar = FlatInBudgetsBar()
    private val inBudgetsAmountsMonth = FlatInBudgetsAmount()
    private val inBudgetsAmountsToday = FlatInBudgetsAmount()
    private val inBudgetsCannotReadComputer = FlatInBudgetsComputerName()
    private val inBudgetsCheckPageComputer = FlatInBudgetsComputerName()
    private val inBudgetsCheckPageFonso = FlatInBudgetsChosenFonso()
    private val inBudgetsCheckPageFonsos = FlatPairOfFonsoIdAndText()
    private val inBudgetsCheckPageProject = FlatInBudgetsChosenProject()
    private val inBudgetsCheckPageProjects = FlatInBudgetsProject()
    private val inBudgetsCheckPageState = FlatInBudgetsCheckState()
    private val inBudgetsCheckStateCheckedKinds = FlatInBudgetsKind()
    private val inBudgetsDecidesRuleMediaRule = FlatInBudgetsMediaRule()
    private val inBudgetsKindAlso = FlatInBudgetsMediaRule()
    private val inBudgetsKindDecides = FlatInBudgetsDecides()
    private val inBudgetsMediaRuleAllowance = FlatInBudgetsAllowance()
    private val inBudgetsMediaRuleCovers = FlatInBudgetsCovers()
    private val inBudgetsMediaRuleWho = FlatInBudgetsWho()
    private val inBudgetsPageCannotRead = FlatInBudgetsCannotRead()
    private val inBudgetsPageShown = FlatInBudgetsShown()
    private val inBudgetsRowAmounts = FlatInBudgetsAmounts()
    private val inBudgetsRowNotes = FlatInBudgetsNote()
    private val inBudgetsRowWhat = FlatInBudgetsWhat()
    private val inBudgetsShownComputer = FlatInBudgetsComputerName()
    private val inBudgetsShownRows = FlatInBudgetsRow()
    private val inBudgetsWhatAboutDiffer = FlatInBudgetsWhichComputer()
    private val inBudgetsWhatComputerComputer = FlatInBudgetsWhichComputer()
    private val inBudgetsWhatComputerDiffers = FlatInBudgetsDifference()
    private val inBudgetsWhatComputerReport = FlatInBudgetsReported()
    private val inBudgetsWhatMediaRuleMediaRule = FlatInBudgetsMediaRule()
    private val inBudgetsWhatReachedOutcome = FlatInBudgetsOutcome()
    private val inBudgetsWhatReachedWhose = FlatInBudgetsWho()
    private val inBudgetsWhatSignInName = FlatInBudgetsSignInName()
    private val inBudgetsWhatUncountedName = FlatInBudgetsSignInName()
    private val inBudgetsWhichComputerPaired = FlatInBudgetsComputerName()
    private val inBudgetsWhoSignInSignInName = FlatInBudgetsSignInName()

    fun inBudgetsPage(from: FlatInBudgetsPage): PageOfBudgets = PageOfBudgets(
        cannotRead = from.cannotRead(inBudgetsPageCannotRead)?.let { inBudgetsCannotRead(it) },
        isReading = from.isReading(),
        shown = from.shown(inBudgetsPageShown)?.let { inBudgetsShown(it) },
    )

    fun inBudgetsCannotRead(from: FlatInBudgetsCannotRead): CannotReadOfBudgets = CannotReadOfBudgets(
        why = inBudgetsWhy(from.why()),
        computer = inBudgetsComputerName(from.computer(inBudgetsCannotReadComputer)),
        computers = from.computers(),
    )

    fun inBudgetsWhy(number: Int): WhyOfBudgets = WhyOfBudgets.entries[number]

    fun inBudgetsComputerName(from: FlatInBudgetsComputerName): ComputerNameOfBudgets = ComputerNameOfBudgets(
        key = ComputerKey(from.key()),
        name = from.name(),
    )

    fun inBudgetsShown(from: FlatInBudgetsShown): ShownOfBudgets = ShownOfBudgets(
        computer = inBudgetsComputerName(from.computer(inBudgetsShownComputer)),
        readAt = from.readAt(),
        readAtSteady = from.readAtSteady(),
        syncedAt = if (from.hasSyncedAt()) from.syncedAt() else null,
        answers = from.answers(),
        rows = list(from.rowsLength()) { inBudgetsRow(from.rows(inBudgetsShownRows, it)) },
        changesAt = if (from.hasChangesAt()) from.changesAt() else null,
    )

    fun inBudgetsRow(from: FlatInBudgetsRow): RowOfBudgets = RowOfBudgets(
        key = RowKeyOfBudgets(from.key()),
        section = inBudgetsSection(from.section()),
        what = inBudgetsWhat(from.what(inBudgetsRowWhat)),
        amounts = from.amounts(inBudgetsRowAmounts)?.let { inBudgetsAmounts(it) },
        notes = list(from.notesLength()) { inBudgetsNote(from.notes(inBudgetsRowNotes, it)) },
    )

    fun inBudgetsSection(number: Int): SectionOfBudgets = SectionOfBudgets.entries[number]

    fun inBudgetsWhat(from: FlatInBudgetsWhat): WhatOfBudgets = when (val variant = from.variant()) {
        FlatInBudgetsWhatVariant.About -> WhatOfBudgets.About(
            timeZone = from.timeZone(),
            noLimits = from.noLimits(),
            differ = list(from.differLength()) { inBudgetsWhichComputer(from.differ(inBudgetsWhatAboutDiffer, it)) },
        )
        FlatInBudgetsWhatVariant.Uncounted -> WhatOfBudgets.Uncounted(
            credential = from.credential(),
            name = from.name(inBudgetsWhatUncountedName)?.let { inBudgetsSignInName(it) },
            calls = from.calls(),
        )
        FlatInBudgetsWhatVariant.Overall -> WhatOfBudgets.Overall
        FlatInBudgetsWhatVariant.Computer -> WhatOfBudgets.Computer(
            computer = inBudgetsWhichComputer(from.computer(inBudgetsWhatComputerComputer)),
            report = inBudgetsReported(from.report(inBudgetsWhatComputerReport)),
            differs = list(from.differsLength()) { inBudgetsDifference(from.differs(inBudgetsWhatComputerDiffers, it)) },
        )
        FlatInBudgetsWhatVariant.EveryFonso -> WhatOfBudgets.EveryFonso
        FlatInBudgetsWhatVariant.Fonso -> WhatOfBudgets.Fonso(
            id = FonsoId(from.id()),
            name = from.fonsoName(),
            ownLimits = from.ownLimits(),
            folded = from.folded(),
        )
        FlatInBudgetsWhatVariant.Project -> WhatOfBudgets.Project(
            name = from.projectName(),
            workspace = from.workspace(),
            folded = from.folded(),
        )
        FlatInBudgetsWhatVariant.SignIn -> WhatOfBudgets.SignIn(
            name = from.name(inBudgetsWhatSignInName)?.let { inBudgetsSignInName(it) },
            folded = from.folded(),
        )
        FlatInBudgetsWhatVariant.More -> WhatOfBudgets.More(
            list = inBudgetsShortList(from.list()),
            count = from.count(),
            isOpen = from.isOpen(),
        )
        FlatInBudgetsWhatVariant.AboutMedia -> WhatOfBudgets.AboutMedia(
            acrossComputers = if (from.hasAcrossComputers()) from.acrossComputers() else null,
            unreadable = from.unreadable(),
            isUnreadable = from.isUnreadable(),
        )
        FlatInBudgetsWhatVariant.NoMediaRule -> WhatOfBudgets.NoMediaRule
        FlatInBudgetsWhatVariant.MediaRule -> WhatOfBudgets.MediaRule(
            mediaRule = inBudgetsMediaRule(from.mediaRule(inBudgetsWhatMediaRuleMediaRule)),
        )
        FlatInBudgetsWhatVariant.AtLimit -> WhatOfBudgets.AtLimit(atLimit = inBudgetsAtLimit(from.atLimit()))
        FlatInBudgetsWhatVariant.WhenUnreachable -> WhatOfBudgets.WhenUnreachable(
            does = inBudgetsWhenUnreachable(from.does()),
            mediaGoesOn = from.mediaGoesOn(),
        )
        FlatInBudgetsWhatVariant.Reached -> WhatOfBudgets.Reached(
            whose = inBudgetsWho(from.whose(inBudgetsWhatReachedWhose)),
            span = inBudgetsSpan(from.span()),
            limit = from.limit(),
            at = from.at(),
            outcome = inBudgetsOutcome(from.outcome(inBudgetsWhatReachedOutcome)),
        )
        else -> throw BadBytes("WhatOfBudgets $variant")
    }

    fun inBudgetsWhichComputer(from: FlatInBudgetsWhichComputer): WhichComputerOfBudgets = WhichComputerOfBudgets(
        paired = from.paired(inBudgetsWhichComputerPaired)?.let { inBudgetsComputerName(it) },
        reported = from.reported(),
    )

    fun inBudgetsSignInName(from: FlatInBudgetsSignInName): SignInNameOfBudgets = SignInNameOfBudgets(
        provider = from.provider(),
        name = from.name(),
        label = from.label(),
    )

    fun inBudgetsReported(from: FlatInBudgetsReported): ReportedOfBudgets = when (val variant = from.variant()) {
        FlatInBudgetsReportedVariant.NotSynced -> ReportedOfBudgets.NotSynced
        FlatInBudgetsReportedVariant.At -> ReportedOfBudgets.At(at = from.at())
        FlatInBudgetsReportedVariant.OutOfDate -> ReportedOfBudgets.OutOfDate(at = from.at())
        FlatInBudgetsReportedVariant.Nothing -> ReportedOfBudgets.Nothing
        else -> throw BadBytes("ReportedOfBudgets $variant")
    }

    fun inBudgetsDifference(from: FlatInBudgetsDifference): DifferenceOfBudgets = when (val variant = from.variant()) {
        FlatInBudgetsDifferenceVariant.Limits -> DifferenceOfBudgets.Limits
        FlatInBudgetsDifferenceVariant.AtLimit -> DifferenceOfBudgets.AtLimit(
            here = inBudgetsAtLimit(from.here()),
            there = inBudgetsAtLimit(from.there()),
        )
        FlatInBudgetsDifferenceVariant.WhenUnreachable -> DifferenceOfBudgets.WhenUnreachable(
            here = inBudgetsWhenUnreachable(from.whenUnreachableHere()),
            there = inBudgetsWhenUnreachable(from.whenUnreachableThere()),
        )
        FlatInBudgetsDifferenceVariant.TimeZone -> DifferenceOfBudgets.TimeZone(here = from.timeZoneHere(), there = from.timeZoneThere())
        FlatInBudgetsDifferenceVariant.Something -> DifferenceOfBudgets.Something
        else -> throw BadBytes("DifferenceOfBudgets $variant")
    }

    fun inBudgetsAtLimit(number: Int): AtLimitOfBudgets = AtLimitOfBudgets.entries[number]

    fun inBudgetsWhenUnreachable(number: Int): WhenUnreachableOfBudgets = WhenUnreachableOfBudgets.entries[number]

    fun inBudgetsShortList(number: Int): ShortListOfBudgets = ShortListOfBudgets.entries[number]

    fun inBudgetsMediaRule(from: FlatInBudgetsMediaRule): MediaRuleOfBudgets = MediaRuleOfBudgets(
        who = inBudgetsWho(from.who(inBudgetsMediaRuleWho)),
        covers = inBudgetsCovers(from.covers(inBudgetsMediaRuleCovers)),
        allowance = inBudgetsAllowance(from.allowance(inBudgetsMediaRuleAllowance)),
    )

    fun inBudgetsWho(from: FlatInBudgetsWho): WhoOfBudgets = when (val variant = from.variant()) {
        FlatInBudgetsWhoVariant.Everyone -> WhoOfBudgets.Everyone
        FlatInBudgetsWhoVariant.Fonso -> WhoOfBudgets.Fonso(id = from.id()?.let { FonsoId(it) }, name = from.name())
        FlatInBudgetsWhoVariant.Project -> WhoOfBudgets.Project(name = from.name())
        FlatInBudgetsWhoVariant.Workspace -> WhoOfBudgets.Workspace(name = from.name())
        FlatInBudgetsWhoVariant.SignIn -> WhoOfBudgets.SignIn(
            name = from.signInName(inBudgetsWhoSignInSignInName)?.let { inBudgetsSignInName(it) },
        )
        FlatInBudgetsWhoVariant.Some -> WhoOfBudgets.Some
        else -> throw BadBytes("WhoOfBudgets $variant")
    }

    fun inBudgetsCovers(from: FlatInBudgetsCovers): CoversOfBudgets = when (val variant = from.variant()) {
        FlatInBudgetsCoversVariant.Everything -> CoversOfBudgets.Everything
        FlatInBudgetsCoversVariant.Only -> CoversOfBudgets.Only(media = inBudgetsMedia(from.media()))
        FlatInBudgetsCoversVariant.Other -> CoversOfBudgets.Other
        else -> throw BadBytes("CoversOfBudgets $variant")
    }

    fun inBudgetsMedia(number: Int): MediaOfBudgets = MediaOfBudgets.entries[number]

    fun inBudgetsAllowance(from: FlatInBudgetsAllowance): AllowanceOfBudgets = when (val variant = from.variant()) {
        FlatInBudgetsAllowanceVariant.AsksEveryTime -> AllowanceOfBudgets.AsksEveryTime
        FlatInBudgetsAllowanceVariant.Limit -> AllowanceOfBudgets.Limit(
            limit = from.limit(),
            per = inBudgetsPer(from.per()),
            left = if (from.hasLeft()) from.left() else null,
        )
        FlatInBudgetsAllowanceVariant.Unreadable -> AllowanceOfBudgets.Unreadable
        else -> throw BadBytes("AllowanceOfBudgets $variant")
    }

    fun inBudgetsPer(number: Int): PerOfBudgets = PerOfBudgets.entries[number]

    fun inBudgetsSpan(number: Int): SpanOfBudgets = SpanOfBudgets.entries[number]

    fun inBudgetsOutcome(from: FlatInBudgetsOutcome): OutcomeOfBudgets = when (val variant = from.variant()) {
        FlatInBudgetsOutcomeVariant.Refused -> OutcomeOfBudgets.Refused
        FlatInBudgetsOutcomeVariant.AskedFirst -> OutcomeOfBudgets.AskedFirst
        FlatInBudgetsOutcomeVariant.Waits -> OutcomeOfBudgets.Waits(computer = ComputerKey(from.computer()), card = from.card())
        else -> throw BadBytes("OutcomeOfBudgets $variant")
    }

    fun inBudgetsAmounts(from: FlatInBudgetsAmounts): AmountsOfBudgets = AmountsOfBudgets(
        today = inBudgetsAmount(from.today(inBudgetsAmountsToday)),
        month = inBudgetsAmount(from.month(inBudgetsAmountsMonth)),
        mark = if (from.hasMark()) inBudgetsAtLimit(from.mark()) else null,
    )

    fun inBudgetsAmount(from: FlatInBudgetsAmount): AmountOfBudgets = AmountOfBudgets(
        spent = if (from.hasSpent()) from.spent() else null,
        limit = if (from.hasLimit()) from.limit() else null,
        reached = from.reached(),
        bar = from.bar(inBudgetsAmountBar)?.let { inBudgetsBar(it) },
    )

    fun inBudgetsBar(from: FlatInBudgetsBar): BarOfBudgets = BarOfBudgets(
        filled = from.filled(),
        tone = inBudgetsTone(from.tone()),
    )

    fun inBudgetsTone(number: Int): ToneOfBudgets = ToneOfBudgets.entries[number]

    fun inBudgetsNote(from: FlatInBudgetsNote): NoteOfBudgets = when (val variant = from.variant()) {
        FlatInBudgetsNoteVariant.HeldToday -> NoteOfBudgets.HeldToday(nanoUsd = from.nanoUsd())
        FlatInBudgetsNoteVariant.NotPriced -> NoteOfBudgets.NotPriced(calls = from.calls())
        FlatInBudgetsNoteVariant.Parts -> NoteOfBudgets.Parts(
            of = inBudgetsSpan(from.of()),
            charged = from.charged(),
            held = from.held(),
            estimated = from.estimated(),
        )
        FlatInBudgetsNoteVariant.CountsOnlyFor -> NoteOfBudgets.CountsOnlyFor(span = inBudgetsSpan(from.span()))
        FlatInBudgetsNoteVariant.CountsForNothing -> NoteOfBudgets.CountsForNothing
        FlatInBudgetsNoteVariant.IncludesLastReport -> NoteOfBudgets.IncludesLastReport
        else -> throw BadBytes("NoteOfBudgets $variant")
    }

    fun inBudgetsCheckPage(from: FlatInBudgetsCheckPage): CheckPageOfBudgets = CheckPageOfBudgets(
        computer = from.computer(inBudgetsCheckPageComputer)?.let { inBudgetsComputerName(it) },
        fonso = from.fonso(inBudgetsCheckPageFonso)?.let { inBudgetsChosenFonso(it) },
        project = from.project(inBudgetsCheckPageProject)?.let { inBudgetsChosenProject(it) },
        fonsos = list(from.fonsosLength()) { pairOfFonsoIdAndText(from.fonsos(inBudgetsCheckPageFonsos, it)) },
        projects = list(from.projectsLength()) { inBudgetsProject(from.projects(inBudgetsCheckPageProjects, it)) },
        state = inBudgetsCheckState(from.state(inBudgetsCheckPageState)),
    )

    fun inBudgetsChosenFonso(from: FlatInBudgetsChosenFonso): ChosenFonsoOfBudgets = ChosenFonsoOfBudgets(
        id = FonsoId(from.id()),
        name = from.name(),
    )

    fun inBudgetsChosenProject(from: FlatInBudgetsChosenProject): ChosenProjectOfBudgets = ChosenProjectOfBudgets(
        id = from.id(),
        name = from.name(),
    )

    fun inBudgetsProject(from: FlatInBudgetsProject): ProjectOfBudgets = ProjectOfBudgets(
        id = from.id(),
        name = from.name(),
        workspace = from.workspace(),
    )

    fun inBudgetsCheckState(from: FlatInBudgetsCheckState): CheckStateOfBudgets = when (val variant = from.variant()) {
        FlatInBudgetsCheckStateVariant.NoComputer -> CheckStateOfBudgets.NoComputer
        FlatInBudgetsCheckStateVariant.NoFonsos -> CheckStateOfBudgets.NoFonsos
        FlatInBudgetsCheckStateVariant.NotChosen -> CheckStateOfBudgets.NotChosen
        FlatInBudgetsCheckStateVariant.Checking -> CheckStateOfBudgets.Checking
        FlatInBudgetsCheckStateVariant.Unreadable -> CheckStateOfBudgets.Unreadable
        FlatInBudgetsCheckStateVariant.CannotRead -> CheckStateOfBudgets.CannotRead(why = inBudgetsWhy(from.why()))
        FlatInBudgetsCheckStateVariant.Checked -> CheckStateOfBudgets.Checked(
            at = from.at(),
            kinds = list(from.kindsLength()) { inBudgetsKind(from.kinds(inBudgetsCheckStateCheckedKinds, it)) },
        )
        else -> throw BadBytes("CheckStateOfBudgets $variant")
    }

    fun inBudgetsKind(from: FlatInBudgetsKind): KindOfBudgets = KindOfBudgets(
        media = inBudgetsMedia(from.media()),
        decides = inBudgetsDecides(from.decides(inBudgetsKindDecides)),
        also = list(from.alsoLength()) { inBudgetsMediaRule(from.also(inBudgetsKindAlso, it)) },
        unreadable = from.unreadable(),
    )

    fun inBudgetsDecides(from: FlatInBudgetsDecides): DecidesOfBudgets = when (val variant = from.variant()) {
        FlatInBudgetsDecidesVariant.Nothing -> DecidesOfBudgets.Nothing
        FlatInBudgetsDecidesVariant.Rule -> DecidesOfBudgets.Rule(
            mediaRule = inBudgetsMediaRule(from.mediaRule(inBudgetsDecidesRuleMediaRule)),
        )
        FlatInBudgetsDecidesVariant.SomeRuleThatAsks -> DecidesOfBudgets.SomeRuleThatAsks
        FlatInBudgetsDecidesVariant.Unreadable -> DecidesOfBudgets.Unreadable
        else -> throw BadBytes("DecidesOfBudgets $variant")
    }

    private fun pairOfFonsoIdAndText(from: FlatPairOfFonsoIdAndText) = Pair(FonsoId(from.first()), from.second())
}
