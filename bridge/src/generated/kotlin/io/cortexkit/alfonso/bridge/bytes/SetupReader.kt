// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.flat.InProgramsModelsWhy as FlatInProgramsModelsWhy
import io.cortexkit.alfonso.bridge.flat.InProgramsProgram as FlatInProgramsProgram
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.InSetupAlso as FlatInSetupAlso
import io.cortexkit.alfonso.bridge.flat.InSetupBegins as FlatInSetupBegins
import io.cortexkit.alfonso.bridge.flat.InSetupBeginsVariant as FlatInSetupBeginsVariant
import io.cortexkit.alfonso.bridge.flat.InSetupHarness as FlatInSetupHarness
import io.cortexkit.alfonso.bridge.flat.InSetupHistory as FlatInSetupHistory
import io.cortexkit.alfonso.bridge.flat.InSetupHistoryVariant as FlatInSetupHistoryVariant
import io.cortexkit.alfonso.bridge.flat.InSetupLine as FlatInSetupLine
import io.cortexkit.alfonso.bridge.flat.InSetupLineVariant as FlatInSetupLineVariant
import io.cortexkit.alfonso.bridge.flat.InSetupMember as FlatInSetupMember
import io.cortexkit.alfonso.bridge.flat.InSetupModel as FlatInSetupModel
import io.cortexkit.alfonso.bridge.flat.InSetupModelList as FlatInSetupModelList
import io.cortexkit.alfonso.bridge.flat.InSetupModelListVariant as FlatInSetupModelListVariant
import io.cortexkit.alfonso.bridge.flat.InSetupMoveCard as FlatInSetupMoveCard
import io.cortexkit.alfonso.bridge.flat.InSetupMoveExplanation as FlatInSetupMoveExplanation
import io.cortexkit.alfonso.bridge.flat.InSetupMoveQuestion as FlatInSetupMoveQuestion
import io.cortexkit.alfonso.bridge.flat.InSetupMoveSheet as FlatInSetupMoveSheet
import io.cortexkit.alfonso.bridge.flat.InSetupMoveSheetVariant as FlatInSetupMoveSheetVariant
import io.cortexkit.alfonso.bridge.flat.InSetupMoveState as FlatInSetupMoveState
import io.cortexkit.alfonso.bridge.flat.InSetupMoveStateVariant as FlatInSetupMoveStateVariant
import io.cortexkit.alfonso.bridge.flat.InSetupOffered as FlatInSetupOffered
import io.cortexkit.alfonso.bridge.flat.InSetupOfferedVariant as FlatInSetupOfferedVariant
import io.cortexkit.alfonso.bridge.flat.InSetupPage as FlatInSetupPage
import io.cortexkit.alfonso.bridge.flat.InSetupPlan as FlatInSetupPlan
import io.cortexkit.alfonso.bridge.flat.InSetupPlanChanges as FlatInSetupPlanChanges
import io.cortexkit.alfonso.bridge.flat.InSetupPlanNews as FlatInSetupPlanNews
import io.cortexkit.alfonso.bridge.flat.InSetupPlanNewsVariant as FlatInSetupPlanNewsVariant
import io.cortexkit.alfonso.bridge.flat.InSetupPlanSheet as FlatInSetupPlanSheet
import io.cortexkit.alfonso.bridge.flat.InSetupPlanSheetVariant as FlatInSetupPlanSheetVariant
import io.cortexkit.alfonso.bridge.flat.InSetupQuiet as FlatInSetupQuiet
import io.cortexkit.alfonso.bridge.flat.InSetupQuietRow as FlatInSetupQuietRow
import io.cortexkit.alfonso.bridge.flat.InSetupQuietVariant as FlatInSetupQuietVariant
import io.cortexkit.alfonso.bridge.flat.InSetupRefusal as FlatInSetupRefusal
import io.cortexkit.alfonso.bridge.flat.InSetupRefusalVariant as FlatInSetupRefusalVariant
import io.cortexkit.alfonso.bridge.flat.InSetupReportsTo as FlatInSetupReportsTo
import io.cortexkit.alfonso.bridge.flat.InSetupReportsToVariant as FlatInSetupReportsToVariant
import io.cortexkit.alfonso.bridge.flat.InSetupRole as FlatInSetupRole
import io.cortexkit.alfonso.bridge.flat.InSetupRoleVariant as FlatInSetupRoleVariant
import io.cortexkit.alfonso.bridge.flat.InSetupSetupTab as FlatInSetupSetupTab
import io.cortexkit.alfonso.bridge.flat.InSetupStart as FlatInSetupStart
import io.cortexkit.alfonso.bridge.flat.InSetupStartState as FlatInSetupStartState
import io.cortexkit.alfonso.bridge.flat.InSetupStartStateVariant as FlatInSetupStartStateVariant
import io.cortexkit.alfonso.bridge.flat.InSetupStep as FlatInSetupStep
import io.cortexkit.alfonso.bridge.flat.InSetupStepState as FlatInSetupStepState
import io.cortexkit.alfonso.bridge.flat.InSetupStepStateVariant as FlatInSetupStepStateVariant
import io.cortexkit.alfonso.bridge.flat.InSetupStopNews as FlatInSetupStopNews
import io.cortexkit.alfonso.bridge.flat.InSetupStopNewsVariant as FlatInSetupStopNewsVariant
import io.cortexkit.alfonso.bridge.flat.InSetupTarget as FlatInSetupTarget
import io.cortexkit.alfonso.bridge.flat.InSetupTeam as FlatInSetupTeam
import io.cortexkit.alfonso.bridge.flat.InSetupTextChange as FlatInSetupTextChange
import io.cortexkit.alfonso.bridge.flat.InSetupTextPart as FlatInSetupTextPart
import io.cortexkit.alfonso.bridge.flat.InSetupTextPartVariant as FlatInSetupTextPartVariant
import io.cortexkit.alfonso.bridge.flat.InSetupToolChange as FlatInSetupToolChange
import io.cortexkit.alfonso.bridge.flat.InSetupTrouble as FlatInSetupTrouble
import io.cortexkit.alfonso.bridge.flat.InSetupTroubleVariant as FlatInSetupTroubleVariant
import io.cortexkit.alfonso.bridge.flat.InSetupWhyNot as FlatInSetupWhyNot
import io.cortexkit.alfonso.bridge.flat.InSetupWhyNotVariant as FlatInSetupWhyNotVariant
import io.cortexkit.alfonso.bridge.flat.InSetupZone as FlatInSetupZone
import io.cortexkit.alfonso.bridge.flat.InSetupZoneChange as FlatInSetupZoneChange
import io.cortexkit.alfonso.bridge.flat.PairOfInSetupModelAndInSetupModel as FlatPairOfInSetupModelAndInSetupModel
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndText as FlatPairOfTextAndText
import io.cortexkit.alfonso.bridge.flat.PairOfU64AndU64 as FlatPairOfU64AndU64
import io.cortexkit.alfonso.bridge.flat.PersonaInfo as FlatPersonaInfo
import io.cortexkit.alfonso.bridge.setup.Also as AlsoOfSetup
import io.cortexkit.alfonso.bridge.setup.ApplyButton as ApplyButtonOfSetup
import io.cortexkit.alfonso.bridge.setup.Begins as BeginsOfSetup
import io.cortexkit.alfonso.bridge.setup.Change as ChangeOfSetup
import io.cortexkit.alfonso.bridge.setup.Harness as HarnessOfSetup
import io.cortexkit.alfonso.bridge.setup.History as HistoryOfSetup
import io.cortexkit.alfonso.bridge.setup.Known as KnownOfSetup
import io.cortexkit.alfonso.bridge.setup.Line as LineOfSetup
import io.cortexkit.alfonso.bridge.setup.Member as MemberOfSetup
import io.cortexkit.alfonso.bridge.setup.Model as ModelOfSetup
import io.cortexkit.alfonso.bridge.setup.ModelList as ModelListOfSetup
import io.cortexkit.alfonso.bridge.setup.MoveCard as MoveCardOfSetup
import io.cortexkit.alfonso.bridge.setup.MoveExplanation as MoveExplanationOfSetup
import io.cortexkit.alfonso.bridge.setup.MoveQuestion as MoveQuestionOfSetup
import io.cortexkit.alfonso.bridge.setup.MoveSheet as MoveSheetOfSetup
import io.cortexkit.alfonso.bridge.setup.MoveState as MoveStateOfSetup
import io.cortexkit.alfonso.bridge.setup.Offered as OfferedOfSetup
import io.cortexkit.alfonso.bridge.setup.OnItsWay as OnItsWayOfSetup
import io.cortexkit.alfonso.bridge.setup.Page as PageOfSetup
import io.cortexkit.alfonso.bridge.setup.Place as PlaceOfSetup
import io.cortexkit.alfonso.bridge.setup.Plan as PlanOfSetup
import io.cortexkit.alfonso.bridge.setup.PlanChanges as PlanChangesOfSetup
import io.cortexkit.alfonso.bridge.setup.PlanNews as PlanNewsOfSetup
import io.cortexkit.alfonso.bridge.setup.PlanRow as PlanRowOfSetup
import io.cortexkit.alfonso.bridge.setup.PlanSheet as PlanSheetOfSetup
import io.cortexkit.alfonso.bridge.setup.QuestionId as QuestionIdOfSetup
import io.cortexkit.alfonso.bridge.setup.Quiet as QuietOfSetup
import io.cortexkit.alfonso.bridge.setup.QuietKind as QuietKindOfSetup
import io.cortexkit.alfonso.bridge.setup.QuietRow as QuietRowOfSetup
import io.cortexkit.alfonso.bridge.setup.Refusal as RefusalOfSetup
import io.cortexkit.alfonso.bridge.setup.Refused as RefusedOfSetup
import io.cortexkit.alfonso.bridge.setup.ReportsTo as ReportsToOfSetup
import io.cortexkit.alfonso.bridge.setup.Role as RoleOfSetup
import io.cortexkit.alfonso.bridge.setup.SetupTab as SetupTabOfSetup
import io.cortexkit.alfonso.bridge.setup.Sign as SignOfSetup
import io.cortexkit.alfonso.bridge.setup.Start as StartOfSetup
import io.cortexkit.alfonso.bridge.setup.StartState as StartStateOfSetup
import io.cortexkit.alfonso.bridge.setup.Step as StepOfSetup
import io.cortexkit.alfonso.bridge.setup.StepName as StepNameOfSetup
import io.cortexkit.alfonso.bridge.setup.StepState as StepStateOfSetup
import io.cortexkit.alfonso.bridge.setup.StopNews as StopNewsOfSetup
import io.cortexkit.alfonso.bridge.setup.Target as TargetOfSetup
import io.cortexkit.alfonso.bridge.setup.Team as TeamOfSetup
import io.cortexkit.alfonso.bridge.setup.TextChange as TextChangeOfSetup
import io.cortexkit.alfonso.bridge.setup.TextPart as TextPartOfSetup
import io.cortexkit.alfonso.bridge.setup.ToolChange as ToolChangeOfSetup
import io.cortexkit.alfonso.bridge.setup.Trouble as TroubleOfSetup
import io.cortexkit.alfonso.bridge.setup.Until as UntilOfSetup
import io.cortexkit.alfonso.bridge.setup.WaitsFor as WaitsForOfSetup
import io.cortexkit.alfonso.bridge.setup.WayBack as WayBackOfSetup
import io.cortexkit.alfonso.bridge.setup.WhyNot as WhyNotOfSetup
import io.cortexkit.alfonso.bridge.setup.Zone as ZoneOfSetup
import io.cortexkit.alfonso.bridge.setup.ZoneChange as ZoneChangeOfSetup

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class SetupReader(private val all: DownReader) {
    private val inSetupBeginsAtRebuildAlso = FlatInSetupAlso()
    private val inSetupHarnessProgram = FlatInProgramsProgram()
    private val inSetupMemberRole = FlatInSetupRole()
    private val inSetupModelListModelsModels = FlatInSetupModel()
    private val inSetupModelListNothingToChooseWhy = FlatInProgramsModelsWhy()
    private val inSetupMoveCardState = FlatInSetupMoveState()
    private val inSetupMoveCardSteps = FlatInSetupStep()
    private val inSetupMoveCardStopNews = FlatInSetupStopNews()
    private val inSetupMoveCardTo = FlatInSetupHarness()
    private val inSetupMoveExplanationHelp = FlatInSentencesSentence()
    private val inSetupMoveExplanationSays = FlatInSentencesSentence()
    private val inSetupMoveQuestionHistory = FlatInSetupHistory()
    private val inSetupMoveQuestionModel = FlatInSetupModel()
    private val inSetupMoveQuestionTo = FlatInSetupHarness()
    private val inSetupMoveSheetHarnessesTargets = FlatInSetupTarget()
    private val inSetupMoveSheetModelsModels = FlatInSetupModelList()
    private val inSetupMoveSheetModelsTo = FlatInSetupHarness()
    private val inSetupMoveSheetQuestionQuestion = FlatInSetupMoveQuestion()
    private val inSetupOfferedNoWhy = FlatInSetupWhyNot()
    private val inSetupOfferedYesHistory = FlatInSetupHistory()
    private val inSetupPageSetup = FlatInSetupSetupTab()
    private val inSetupPageTeam = FlatInSetupTeam()
    private val inSetupPlanBegins = FlatInSetupBegins()
    private val inSetupPlanChanges = FlatInSetupPlanChanges()
    private val inSetupPlanChangesInstructions = FlatInSetupTextChange()
    private val inSetupPlanChangesModel = FlatPairOfInSetupModelAndInSetupModel()
    private val inSetupPlanChangesTools = FlatInSetupToolChange()
    private val inSetupPlanNews = FlatInSetupPlanNews()
    private val inSetupPlanNewsTroubleTrouble = FlatInSetupTrouble()
    private val inSetupPlanSeesNow = FlatInSetupModel()
    private val inSetupPlanSheetWaitsPlan = FlatInSetupPlan()
    private val inSetupQuietRowNews = FlatInSetupTrouble()
    private val inSetupQuietRowState = FlatInSetupQuiet()
    private val inSetupReportsToFonsoMember = FlatInSetupMember()
    private val inSetupSetupTabCard = FlatInSetupMoveCard()
    private val inSetupSetupTabHarness = FlatInSetupHarness()
    private val inSetupSetupTabModel = FlatInSetupModel()
    private val inSetupSetupTabMoveSheet = FlatInSetupMoveSheet()
    private val inSetupSetupTabPersona = FlatPersonaInfo()
    private val inSetupSetupTabPlanSheet = FlatInSetupPlanSheet()
    private val inSetupSetupTabQuiet = FlatInSetupQuietRow()
    private val inSetupSetupTabStart = FlatInSetupStart()
    private val inSetupStartState = FlatInSetupStartState()
    private val inSetupStartStateTroubleTrouble = FlatInSetupTrouble()
    private val inSetupStartTo = FlatInSetupHarness()
    private val inSetupStepCount = FlatPairOfU64AndU64()
    private val inSetupStepState = FlatInSetupStepState()
    private val inSetupStopNewsTroubleTrouble = FlatInSetupTrouble()
    private val inSetupTargetHarness = FlatInSetupHarness()
    private val inSetupTargetOffer = FlatInSetupOffered()
    private val inSetupTeamInProject = FlatInSetupMember()
    private val inSetupTeamReports = FlatInSetupMember()
    private val inSetupTeamReportsTo = FlatInSetupReportsTo()
    private val inSetupTextChangeLines = FlatInSetupLine()
    private val inSetupTextChangePart = FlatInSetupTextPart()
    private val inSetupToolChangeWords = FlatPairOfTextAndText()
    private val inSetupTroubleRefusedRefusal = FlatInSetupRefusal()
    private val inSetupZoneChanges = FlatInSetupZoneChange()
    private val pairOfInSetupModelAndInSetupModelFirst = FlatInSetupModel()
    private val pairOfInSetupModelAndInSetupModelSecond = FlatInSetupModel()

    fun inSetupPlace(number: Int): PlaceOfSetup = PlaceOfSetup.entries[number]

    fun inSetupPage(from: FlatInSetupPage, last: PageOfSetup? = null): PageOfSetup = PageOfSetup(
        fonso = FonsoId(from.fonso()),
        computer = from.computer()?.let { ComputerKey(it) },
        details = inSetupKnown(from.details()),
        readAt = if (from.hasReadAt()) from.readAt() else null,
        isCurrent = from.isCurrent(),
        team = inSetupTeam(from.team(inSetupPageTeam)),
        setup = inSetupSetupTab(from.setup(inSetupPageSetup), last?.setup),
    )

    fun inSetupKnown(number: Int): KnownOfSetup = KnownOfSetup.entries[number]

    fun inSetupTeam(from: FlatInSetupTeam): TeamOfSetup = TeamOfSetup(
        project = from.project(),
        projectId = from.projectId(),
        purpose = from.purpose(),
        reportsTo = from.reportsTo(inSetupTeamReportsTo)?.let { inSetupReportsTo(it) },
        reports = list(from.reportsLength()) { inSetupMember(from.reports(inSetupTeamReports, it)) },
        workspaceMemory = from.workspaceMemory(),
        inProject = list(from.inProjectLength()) { inSetupMember(from.inProject(inSetupTeamInProject, it)) },
    )

    fun inSetupReportsTo(from: FlatInSetupReportsTo): ReportsToOfSetup = when (val variant = from.variant()) {
        FlatInSetupReportsToVariant.You -> ReportsToOfSetup.You
        FlatInSetupReportsToVariant.Fonso -> ReportsToOfSetup.Fonso(member = inSetupMember(from.member(inSetupReportsToFonsoMember)))
        else -> throw BadBytes("ReportsToOfSetup $variant")
    }

    fun inSetupMember(from: FlatInSetupMember): MemberOfSetup = MemberOfSetup(
        fonso = FonsoId(from.fonso()),
        name = from.name(),
        role = from.role(inSetupMemberRole)?.let { inSetupRole(it) },
        purpose = from.purpose(),
        sign = if (from.hasSign()) inSetupSign(from.sign()) else null,
    )

    fun inSetupRole(from: FlatInSetupRole): RoleOfSetup = when (val variant = from.variant()) {
        FlatInSetupRoleVariant.Head -> RoleOfSetup.Head
        FlatInSetupRoleVariant.HeadOfProject -> RoleOfSetup.HeadOfProject(name = from.name())
        FlatInSetupRoleVariant.WorkspaceHead -> RoleOfSetup.WorkspaceHead
        FlatInSetupRoleVariant.HeadOfWorkspace -> RoleOfSetup.HeadOfWorkspace(name = from.name())
        else -> throw BadBytes("RoleOfSetup $variant")
    }

    fun inSetupSign(number: Int): SignOfSetup = SignOfSetup.entries[number]

    fun inSetupSetupTab(from: FlatInSetupSetupTab, last: SetupTabOfSetup? = null): SetupTabOfSetup = SetupTabOfSetup(
        persona = from.persona(inSetupSetupTabPersona)?.let { all.wire.personaInfo(it) },
        harness = from.harness(inSetupSetupTabHarness)?.let { inSetupHarness(it) },
        model = from.model(inSetupSetupTabModel)?.let { inSetupModel(it) },
        plan = if (from.hasPlan()) inSetupPlanRow(from.plan()) else null,
        canMove = from.canMove(),
        targets = inSetupKnown(from.targets()),
        start = from.start(inSetupSetupTabStart)?.let { inSetupStart(it) },
        card = from.card(inSetupSetupTabCard)?.let { inSetupMoveCard(it, last?.card) },
        quiet = list(from.quietLength()) { inSetupQuietRow(from.quiet(inSetupSetupTabQuiet, it)) },
        planSheet = from.planSheet(inSetupSetupTabPlanSheet)?.let { inSetupPlanSheet(it, last?.planSheet) },
        moveSheet = from.moveSheet(inSetupSetupTabMoveSheet)?.let { inSetupMoveSheet(it, last?.moveSheet) },
    )

    fun inSetupHarness(from: FlatInSetupHarness): HarnessOfSetup = HarnessOfSetup(
        id = from.id(),
        name = from.name(),
        program = all.programs.inProgramsProgram(from.program(inSetupHarnessProgram)),
    )

    fun inSetupModel(from: FlatInSetupModel): ModelOfSetup = ModelOfSetup(
        provider = from.provider(),
        model = from.model(),
        variant = from.variantIt(),
        serviceTier = from.serviceTier(),
    )

    fun inSetupPlanRow(number: Int): PlanRowOfSetup = PlanRowOfSetup.entries[number]

    fun inSetupStart(from: FlatInSetupStart): StartOfSetup = StartOfSetup(
        to = inSetupHarness(from.to(inSetupStartTo)),
        state = inSetupStartState(from.state(inSetupStartState)),
    )

    fun inSetupStartState(from: FlatInSetupStartState): StartStateOfSetup = when (val variant = from.variant()) {
        FlatInSetupStartStateVariant.OnItsWay -> StartStateOfSetup.OnItsWay(onItsWay = inSetupOnItsWay(from.onItsWay()))
        FlatInSetupStartStateVariant.Trouble -> StartStateOfSetup.Trouble(
            trouble = inSetupTrouble(from.trouble(inSetupStartStateTroubleTrouble)),
        )
        else -> throw BadBytes("StartStateOfSetup $variant")
    }

    fun inSetupOnItsWay(number: Int): OnItsWayOfSetup = OnItsWayOfSetup.entries[number]

    fun inSetupTrouble(from: FlatInSetupTrouble): TroubleOfSetup = when (val variant = from.variant()) {
        FlatInSetupTroubleVariant.Refused -> TroubleOfSetup.Refused(refusal = inSetupRefusal(from.refusal(inSetupTroubleRefusedRefusal)))
        FlatInSetupTroubleVariant.NotSent -> TroubleOfSetup.NotSent
        FlatInSetupTroubleVariant.NotKnown -> TroubleOfSetup.NotKnown
        else -> throw BadBytes("TroubleOfSetup $variant")
    }

    fun inSetupRefusal(from: FlatInSetupRefusal): RefusalOfSetup = when (val variant = from.variant()) {
        FlatInSetupRefusalVariant.FonsoMoves -> RefusalOfSetup.FonsoMoves
        FlatInSetupRefusalVariant.Storage -> RefusalOfSetup.Storage
        FlatInSetupRefusalVariant.Code -> RefusalOfSetup.Code(code = from.code())
        else -> throw BadBytes("RefusalOfSetup $variant")
    }

    fun inSetupMoveCard(from: FlatInSetupMoveCard, last: MoveCardOfSetup? = null): MoveCardOfSetup = MoveCardOfSetup(
        switch = from.switchIt(),
        to = inSetupHarness(from.to(inSetupMoveCardTo)),
        state = inSetupMoveState(from.state(inSetupMoveCardState)),
        steps = if (from.stepsSame()) before(last).steps else list(from.stepsLength()) { inSetupStep(from.steps(inSetupMoveCardSteps, it)) },
        canStop = from.canStop(),
        stop = if (from.hasStop()) inSetupOnItsWay(from.stop()) else null,
        stopNews = from.stopNews(inSetupMoveCardStopNews)?.let { inSetupStopNews(it) },
        canTryAgain = from.canTryAgain(),
    )

    fun inSetupMoveState(from: FlatInSetupMoveState): MoveStateOfSetup = when (val variant = from.variant()) {
        FlatInSetupMoveStateVariant.Moves -> MoveStateOfSetup.Moves
        FlatInSetupMoveStateVariant.GoesBack -> MoveStateOfSetup.GoesBack
        FlatInSetupMoveStateVariant.Stuck -> MoveStateOfSetup.Stuck(says = from.says())
        FlatInSetupMoveStateVariant.Done -> MoveStateOfSetup.Done
        FlatInSetupMoveStateVariant.Stopped -> MoveStateOfSetup.Stopped(
            byPerson = from.byPerson(),
            during = if (from.hasDuring()) inSetupStepName(from.during()) else null,
            says = from.says(),
        )
        else -> throw BadBytes("MoveStateOfSetup $variant")
    }

    fun inSetupStepName(number: Int): StepNameOfSetup = StepNameOfSetup.entries[number]

    fun inSetupStep(from: FlatInSetupStep): StepOfSetup = StepOfSetup(
        name = inSetupStepName(from.name()),
        state = inSetupStepState(from.state(inSetupStepState)),
        count = from.count(inSetupStepCount)?.let { pairOfU64AndU64(it) },
    )

    fun inSetupStepState(from: FlatInSetupStepState): StepStateOfSetup = when (val variant = from.variant()) {
        FlatInSetupStepStateVariant.Done -> StepStateOfSetup.Done
        FlatInSetupStepStateVariant.Running -> StepStateOfSetup.Running
        FlatInSetupStepStateVariant.Waiting -> StepStateOfSetup.Waiting(
            until = if (from.hasUntil()) from.until() else null,
            waitsFor = if (from.hasWaitsFor()) inSetupWaitsFor(from.waitsFor()) else null,
        )
        FlatInSetupStepStateVariant.Failed -> StepStateOfSetup.Failed
        FlatInSetupStepStateVariant.NotYet -> StepStateOfSetup.NotYet
        else -> throw BadBytes("StepStateOfSetup $variant")
    }

    fun inSetupWaitsFor(number: Int): WaitsForOfSetup = WaitsForOfSetup.entries[number]

    fun inSetupStopNews(from: FlatInSetupStopNews): StopNewsOfSetup = when (val variant = from.variant()) {
        FlatInSetupStopNewsVariant.TooLate -> StopNewsOfSetup.TooLate
        FlatInSetupStopNewsVariant.Trouble -> StopNewsOfSetup.Trouble(trouble = inSetupTrouble(from.trouble(inSetupStopNewsTroubleTrouble)))
        else -> throw BadBytes("StopNewsOfSetup $variant")
    }

    fun inSetupQuietRow(from: FlatInSetupQuietRow): QuietRowOfSetup = QuietRowOfSetup(
        kind = inSetupQuietKind(from.kind()),
        state = from.state(inSetupQuietRowState)?.let { inSetupQuiet(it) },
        choices = list(from.choicesLength()) { inSetupUntil(from.choices(it)) },
        canEnd = from.canEnd(),
        isSending = from.isSending(),
        news = from.news(inSetupQuietRowNews)?.let { inSetupTrouble(it) },
    )

    fun inSetupQuietKind(number: Int): QuietKindOfSetup = QuietKindOfSetup.entries[number]

    fun inSetupQuiet(from: FlatInSetupQuiet): QuietOfSetup = when (val variant = from.variant()) {
        FlatInSetupQuietVariant.ByPerson -> QuietOfSetup.ByPerson(until = if (from.hasUntil()) from.until() else null)
        FlatInSetupQuietVariant.ByItself -> QuietOfSetup.ByItself(until = from.byItselfUntil())
        FlatInSetupQuietVariant.ForAll -> QuietOfSetup.ForAll(until = if (from.hasUntil()) from.until() else null)
        FlatInSetupQuietVariant.UntilRestart -> QuietOfSetup.UntilRestart
        else -> throw BadBytes("QuietOfSetup $variant")
    }

    fun inSetupUntil(number: Int): UntilOfSetup = UntilOfSetup.entries[number]

    fun inSetupPlanSheet(from: FlatInSetupPlanSheet, last: PlanSheetOfSetup? = null): PlanSheetOfSetup = when (val variant = from.variant()) {
        FlatInSetupPlanSheetVariant.Reading -> PlanSheetOfSetup.Reading
        FlatInSetupPlanSheetVariant.Failed -> PlanSheetOfSetup.Failed
        FlatInSetupPlanSheetVariant.NotOffered -> PlanSheetOfSetup.NotOffered
        FlatInSetupPlanSheetVariant.Latest -> PlanSheetOfSetup.Latest
        FlatInSetupPlanSheetVariant.NothingWaits -> PlanSheetOfSetup.NothingWaits
        FlatInSetupPlanSheetVariant.Waits -> PlanSheetOfSetup.Waits(
            plan = inSetupPlan(from.plan(inSetupPlanSheetWaitsPlan), (last as? PlanSheetOfSetup.Waits)?.plan),
        )
        else -> throw BadBytes("PlanSheetOfSetup $variant")
    }

    fun inSetupPlan(from: FlatInSetupPlan, last: PlanOfSetup? = null): PlanOfSetup = PlanOfSetup(
        generation = if (from.hasGeneration()) from.generation() else null,
        begins = from.begins(inSetupPlanBegins)?.let { inSetupBegins(it) },
        changes = if (from.changesSame()) before(last).changes else inSetupPlanChanges(from.changes(inSetupPlanChanges)),
        isInternal = from.isInternal(),
        seesNow = from.seesNow(inSetupPlanSeesNow)?.let { inSetupModel(it) },
        buttons = list(from.buttonsLength()) { inSetupApplyButton(from.buttons(it)) },
        canTap = from.canTap(),
        cannotWait = from.cannotWait(),
        mayLoseThinking = from.mayLoseThinking(),
        isWorking = from.isWorking(),
        tap = if (from.hasTap()) inSetupOnItsWay(from.tap()) else null,
        news = from.news(inSetupPlanNews)?.let { inSetupPlanNews(it) },
    )

    fun inSetupBegins(from: FlatInSetupBegins): BeginsOfSetup = when (val variant = from.variant()) {
        FlatInSetupBeginsVariant.AtRebuild -> BeginsOfSetup.AtRebuild(also = from.also(inSetupBeginsAtRebuildAlso)?.let { inSetupAlso(it) })
        FlatInSetupBeginsVariant.AtReduction -> BeginsOfSetup.AtReduction
        FlatInSetupBeginsVariant.CannotWait -> BeginsOfSetup.CannotWait
        FlatInSetupBeginsVariant.WithNextMessage -> BeginsOfSetup.WithNextMessage(afterThisTurn = from.afterThisTurn())
        else -> throw BadBytes("BeginsOfSetup $variant")
    }

    fun inSetupAlso(from: FlatInSetupAlso): AlsoOfSetup = AlsoOfSetup(
        after = from.after(),
        atReduction = from.atReduction(),
    )

    fun inSetupPlanChanges(from: FlatInSetupPlanChanges): PlanChangesOfSetup = PlanChangesOfSetup(
        model = from.model(inSetupPlanChangesModel)?.let { pairOfInSetupModelAndInSetupModel(it) },
        tools = list(from.toolsLength()) { inSetupToolChange(from.tools(inSetupPlanChangesTools, it)) },
        instructions = list(from.instructionsLength()) { inSetupTextChange(from.instructions(inSetupPlanChangesInstructions, it)) },
        notices = from.notices(),
    )

    fun inSetupToolChange(from: FlatInSetupToolChange): ToolChangeOfSetup = ToolChangeOfSetup(
        name = from.name(),
        module = from.module(),
        change = inSetupChange(from.change()),
        words = from.words(inSetupToolChangeWords)?.let { pairOfTextAndText(it) },
    )

    fun inSetupChange(number: Int): ChangeOfSetup = ChangeOfSetup.entries[number]

    fun inSetupTextChange(from: FlatInSetupTextChange): TextChangeOfSetup = TextChangeOfSetup(
        part = inSetupTextPart(from.part(inSetupTextChangePart)),
        module = from.module(),
        change = inSetupChange(from.change()),
        lines = if (from.linesVector() == null) null else list(from.linesLength()) { inSetupLine(from.lines(inSetupTextChangeLines, it)) },
        isCut = from.isCut(),
    )

    fun inSetupTextPart(from: FlatInSetupTextPart): TextPartOfSetup = when (val variant = from.variant()) {
        FlatInSetupTextPartVariant.OfThisFonso -> TextPartOfSetup.OfThisFonso
        FlatInSetupTextPartVariant.Titled -> TextPartOfSetup.Titled(title = from.title())
        FlatInSetupTextPartVariant.Other -> TextPartOfSetup.Other
        else -> throw BadBytes("TextPartOfSetup $variant")
    }

    fun inSetupLine(from: FlatInSetupLine): LineOfSetup = when (val variant = from.variant()) {
        FlatInSetupLineVariant.Before -> LineOfSetup.Before(text = from.text())
        FlatInSetupLineVariant.After -> LineOfSetup.After(text = from.text())
        else -> throw BadBytes("LineOfSetup $variant")
    }

    fun inSetupApplyButton(number: Int): ApplyButtonOfSetup = ApplyButtonOfSetup.entries[number]

    fun inSetupPlanNews(from: FlatInSetupPlanNews): PlanNewsOfSetup = when (val variant = from.variant()) {
        FlatInSetupPlanNewsVariant.Replaced -> PlanNewsOfSetup.Replaced
        FlatInSetupPlanNewsVariant.CannotWaitNow -> PlanNewsOfSetup.CannotWaitNow
        FlatInSetupPlanNewsVariant.Trouble -> PlanNewsOfSetup.Trouble(trouble = inSetupTrouble(from.trouble(inSetupPlanNewsTroubleTrouble)))
        else -> throw BadBytes("PlanNewsOfSetup $variant")
    }

    fun inSetupMoveSheet(from: FlatInSetupMoveSheet, last: MoveSheetOfSetup? = null): MoveSheetOfSetup = when (val variant = from.variant()) {
        FlatInSetupMoveSheetVariant.Harnesses -> MoveSheetOfSetup.Harnesses(
            targets = if (from.targetsSame()) before((last as? MoveSheetOfSetup.Harnesses)).targets else list(from.targetsLength()) { inSetupTarget(from.targets(inSetupMoveSheetHarnessesTargets, it)) },
        )
        FlatInSetupMoveSheetVariant.Models -> MoveSheetOfSetup.Models(
            to = inSetupHarness(from.to(inSetupMoveSheetModelsTo)),
            models = from.models(inSetupMoveSheetModelsModels)?.let { inSetupModelList(it, (last as? MoveSheetOfSetup.Models)?.models) },
        )
        FlatInSetupMoveSheetVariant.Question -> MoveSheetOfSetup.Question(
            question = inSetupMoveQuestion(from.question(inSetupMoveSheetQuestionQuestion)),
        )
        else -> throw BadBytes("MoveSheetOfSetup $variant")
    }

    fun inSetupTarget(from: FlatInSetupTarget): TargetOfSetup = TargetOfSetup(
        harness = inSetupHarness(from.harness(inSetupTargetHarness)),
        module = from.module(),
        offer = inSetupOffered(from.offer(inSetupTargetOffer)),
    )

    fun inSetupOffered(from: FlatInSetupOffered): OfferedOfSetup = when (val variant = from.variant()) {
        FlatInSetupOfferedVariant.Yes -> OfferedOfSetup.Yes(
            history = inSetupHistory(from.history(inSetupOfferedYesHistory)),
            notice = from.notice(),
        )
        FlatInSetupOfferedVariant.No -> OfferedOfSetup.No(why = inSetupWhyNot(from.why(inSetupOfferedNoWhy)))
        else -> throw BadBytes("OfferedOfSetup $variant")
    }

    fun inSetupHistory(from: FlatInSetupHistory): HistoryOfSetup = when (val variant = from.variant()) {
        FlatInSetupHistoryVariant.Copied -> HistoryOfSetup.Copied(wayBack = inSetupWayBack(from.wayBack()))
        FlatInSetupHistoryVariant.StaysBehind -> HistoryOfSetup.StaysBehind
        else -> throw BadBytes("HistoryOfSetup $variant")
    }

    fun inSetupWayBack(number: Int): WayBackOfSetup = WayBackOfSetup.entries[number]

    fun inSetupWhyNot(from: FlatInSetupWhyNot): WhyNotOfSetup = when (val variant = from.variant()) {
        FlatInSetupWhyNotVariant.RunsOnIt -> WhyNotOfSetup.RunsOnIt
        FlatInSetupWhyNotVariant.NotSupported -> WhyNotOfSetup.NotSupported
        FlatInSetupWhyNotVariant.NotReady -> WhyNotOfSetup.NotReady(services = list(from.servicesLength()) { from.services(it) })
        FlatInSetupWhyNotVariant.FonsoMoves -> WhyNotOfSetup.FonsoMoves
        FlatInSetupWhyNotVariant.HistoryCannotLeave -> WhyNotOfSetup.HistoryCannotLeave
        FlatInSetupWhyNotVariant.HistoryCannotArrive -> WhyNotOfSetup.HistoryCannotArrive
        FlatInSetupWhyNotVariant.HistoryUnreadable -> WhyNotOfSetup.HistoryUnreadable
        FlatInSetupWhyNotVariant.MemoryCannotFollow -> WhyNotOfSetup.MemoryCannotFollow
        FlatInSetupWhyNotVariant.Other -> WhyNotOfSetup.Other
        else -> throw BadBytes("WhyNotOfSetup $variant")
    }

    fun inSetupModelList(from: FlatInSetupModelList, last: ModelListOfSetup? = null): ModelListOfSetup = when (val variant = from.variant()) {
        FlatInSetupModelListVariant.Models -> ModelListOfSetup.Models(
            models = if (from.modelsSame()) before((last as? ModelListOfSetup.Models)).models else list(from.modelsLength()) { inSetupModel(from.models(inSetupModelListModelsModels, it)) },
        )
        FlatInSetupModelListVariant.NothingToChoose -> ModelListOfSetup.NothingToChoose(
            why = all.programs.inProgramsModelsWhy(from.why(inSetupModelListNothingToChooseWhy)),
        )
        FlatInSetupModelListVariant.Failed -> ModelListOfSetup.Failed
        else -> throw BadBytes("ModelListOfSetup $variant")
    }

    fun inSetupMoveQuestion(from: FlatInSetupMoveQuestion): MoveQuestionOfSetup = MoveQuestionOfSetup(
        id = QuestionIdOfSetup(from.id()),
        to = inSetupHarness(from.to(inSetupMoveQuestionTo)),
        model = inSetupModel(from.model(inSetupMoveQuestionModel)),
        history = inSetupHistory(from.history(inSetupMoveQuestionHistory)),
        notice = from.notice(),
        hasChanged = from.hasChanged(),
        canConfirm = from.canConfirm(),
    )

    fun inSetupRefused(number: Int): RefusedOfSetup = RefusedOfSetup.entries[number]

    fun inSetupMoveExplanation(from: FlatInSetupMoveExplanation): MoveExplanationOfSetup = MoveExplanationOfSetup(
        says = all.sentences.inSentencesSentence(from.says(inSetupMoveExplanationSays)),
        help = from.help(inSetupMoveExplanationHelp)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inSetupZone(from: FlatInSetupZone): ZoneOfSetup = ZoneOfSetup(
        offset = from.offset(),
        changes = list(from.changesLength()) { inSetupZoneChange(from.changes(inSetupZoneChanges, it)) },
    )

    fun inSetupZoneChange(from: FlatInSetupZoneChange): ZoneChangeOfSetup = ZoneChangeOfSetup(
        at = from.at(),
        offset = from.offset(),
    )

    private fun pairOfInSetupModelAndInSetupModel(from: FlatPairOfInSetupModelAndInSetupModel) = Pair(inSetupModel(from.first(pairOfInSetupModelAndInSetupModelFirst)), inSetupModel(from.second(pairOfInSetupModelAndInSetupModelSecond)))

    private fun pairOfTextAndText(from: FlatPairOfTextAndText) = Pair(from.first(), from.second())

    private fun pairOfU64AndU64(from: FlatPairOfU64AndU64) = Pair(from.first(), from.second())
}
