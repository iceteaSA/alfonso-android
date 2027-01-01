// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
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
import io.cortexkit.alfonso.bridge.setup.Also as AlsoOfSetup
import io.cortexkit.alfonso.bridge.setup.Begins as BeginsOfSetup
import io.cortexkit.alfonso.bridge.setup.Harness as HarnessOfSetup
import io.cortexkit.alfonso.bridge.setup.History as HistoryOfSetup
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
import io.cortexkit.alfonso.bridge.setup.Page as PageOfSetup
import io.cortexkit.alfonso.bridge.setup.Plan as PlanOfSetup
import io.cortexkit.alfonso.bridge.setup.PlanChanges as PlanChangesOfSetup
import io.cortexkit.alfonso.bridge.setup.PlanNews as PlanNewsOfSetup
import io.cortexkit.alfonso.bridge.setup.PlanSheet as PlanSheetOfSetup
import io.cortexkit.alfonso.bridge.setup.Quiet as QuietOfSetup
import io.cortexkit.alfonso.bridge.setup.QuietRow as QuietRowOfSetup
import io.cortexkit.alfonso.bridge.setup.Refusal as RefusalOfSetup
import io.cortexkit.alfonso.bridge.setup.ReportsTo as ReportsToOfSetup
import io.cortexkit.alfonso.bridge.setup.Role as RoleOfSetup
import io.cortexkit.alfonso.bridge.setup.SetupTab as SetupTabOfSetup
import io.cortexkit.alfonso.bridge.setup.Start as StartOfSetup
import io.cortexkit.alfonso.bridge.setup.StartState as StartStateOfSetup
import io.cortexkit.alfonso.bridge.setup.Step as StepOfSetup
import io.cortexkit.alfonso.bridge.setup.StepState as StepStateOfSetup
import io.cortexkit.alfonso.bridge.setup.StopNews as StopNewsOfSetup
import io.cortexkit.alfonso.bridge.setup.Target as TargetOfSetup
import io.cortexkit.alfonso.bridge.setup.Team as TeamOfSetup
import io.cortexkit.alfonso.bridge.setup.TextChange as TextChangeOfSetup
import io.cortexkit.alfonso.bridge.setup.TextPart as TextPartOfSetup
import io.cortexkit.alfonso.bridge.setup.ToolChange as ToolChangeOfSetup
import io.cortexkit.alfonso.bridge.setup.Trouble as TroubleOfSetup
import io.cortexkit.alfonso.bridge.setup.WhyNot as WhyNotOfSetup
import io.cortexkit.alfonso.bridge.setup.Zone as ZoneOfSetup
import io.cortexkit.alfonso.bridge.setup.ZoneChange as ZoneChangeOfSetup

/** Each function puts one value into the buffer and returns its place there. */
internal class SetupDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inSetupPage(from: PageOfSetup): Int {
        val fonso = text(from.fonso.text)
        val computer = from.computer?.let { text(it.text) } ?: 0
        val team = inSetupTeam(from.team)
        val setup = inSetupSetupTab(from.setup)
        FlatInSetupPage.startInSetupPage(to)
        FlatInSetupPage.addFonso(to, fonso)
        FlatInSetupPage.addComputer(to, computer)
        FlatInSetupPage.addDetails(to, from.details.ordinal)
        from.readAt?.let { present { FlatInSetupPage.addReadAt(to, it) } }
        FlatInSetupPage.addIsCurrent(to, from.isCurrent)
        FlatInSetupPage.addTeam(to, team)
        FlatInSetupPage.addSetup(to, setup)
        return FlatInSetupPage.endInSetupPage(to)
    }

    fun inSetupTeam(from: TeamOfSetup): Int {
        val project = from.project?.let { text(it) } ?: 0
        val projectId = from.projectId?.let { text(it) } ?: 0
        val purpose = from.purpose?.let { text(it) } ?: 0
        val reportsTo = from.reportsTo?.let { inSetupReportsTo(it) } ?: 0
        val reports = places(from.reports) { inSetupMember(it) }
        val workspaceMemory = from.workspaceMemory?.let { text(it) } ?: 0
        val inProject = places(from.inProject) { inSetupMember(it) }
        FlatInSetupTeam.startInSetupTeam(to)
        FlatInSetupTeam.addProject(to, project)
        FlatInSetupTeam.addProjectId(to, projectId)
        FlatInSetupTeam.addPurpose(to, purpose)
        FlatInSetupTeam.addReportsTo(to, reportsTo)
        FlatInSetupTeam.addReports(to, reports)
        FlatInSetupTeam.addWorkspaceMemory(to, workspaceMemory)
        FlatInSetupTeam.addInProject(to, inProject)
        return FlatInSetupTeam.endInSetupTeam(to)
    }

    fun inSetupReportsTo(from: ReportsToOfSetup): Int = when (from) {
        ReportsToOfSetup.You -> {
            FlatInSetupReportsTo.startInSetupReportsTo(to)
            FlatInSetupReportsTo.addVariant(to, FlatInSetupReportsToVariant.You)
            FlatInSetupReportsTo.endInSetupReportsTo(to)
        }
        is ReportsToOfSetup.Fonso -> {
            val member = inSetupMember(from.member)
            FlatInSetupReportsTo.startInSetupReportsTo(to)
            FlatInSetupReportsTo.addVariant(to, FlatInSetupReportsToVariant.Fonso)
            FlatInSetupReportsTo.addMember(to, member)
            FlatInSetupReportsTo.endInSetupReportsTo(to)
        }
    }

    fun inSetupMember(from: MemberOfSetup): Int {
        val fonso = text(from.fonso.text)
        val name = text(from.name)
        val role = from.role?.let { inSetupRole(it) } ?: 0
        val purpose = from.purpose?.let { text(it) } ?: 0
        FlatInSetupMember.startInSetupMember(to)
        FlatInSetupMember.addFonso(to, fonso)
        FlatInSetupMember.addName(to, name)
        FlatInSetupMember.addRole(to, role)
        FlatInSetupMember.addPurpose(to, purpose)
        from.sign?.let { present { FlatInSetupMember.addSign(to, it.ordinal) } }
        return FlatInSetupMember.endInSetupMember(to)
    }

    fun inSetupRole(from: RoleOfSetup): Int = when (from) {
        RoleOfSetup.Head -> {
            FlatInSetupRole.startInSetupRole(to)
            FlatInSetupRole.addVariant(to, FlatInSetupRoleVariant.Head)
            FlatInSetupRole.endInSetupRole(to)
        }
        is RoleOfSetup.HeadOfProject -> {
            val name = text(from.name)
            FlatInSetupRole.startInSetupRole(to)
            FlatInSetupRole.addVariant(to, FlatInSetupRoleVariant.HeadOfProject)
            FlatInSetupRole.addName(to, name)
            FlatInSetupRole.endInSetupRole(to)
        }
        RoleOfSetup.WorkspaceHead -> {
            FlatInSetupRole.startInSetupRole(to)
            FlatInSetupRole.addVariant(to, FlatInSetupRoleVariant.WorkspaceHead)
            FlatInSetupRole.endInSetupRole(to)
        }
        is RoleOfSetup.HeadOfWorkspace -> {
            val name = text(from.name)
            FlatInSetupRole.startInSetupRole(to)
            FlatInSetupRole.addVariant(to, FlatInSetupRoleVariant.HeadOfWorkspace)
            FlatInSetupRole.addName(to, name)
            FlatInSetupRole.endInSetupRole(to)
        }
    }

    fun inSetupSetupTab(from: SetupTabOfSetup): Int {
        val persona = from.persona?.let { all.wire.personaInfo(it) } ?: 0
        val harness = from.harness?.let { inSetupHarness(it) } ?: 0
        val model = from.model?.let { inSetupModel(it) } ?: 0
        val start = from.start?.let { inSetupStart(it) } ?: 0
        val card = from.card?.let { inSetupMoveCard(it) } ?: 0
        val quiet = places(from.quiet) { inSetupQuietRow(it) }
        val planSheet = from.planSheet?.let { inSetupPlanSheet(it) } ?: 0
        val moveSheet = from.moveSheet?.let { inSetupMoveSheet(it) } ?: 0
        FlatInSetupSetupTab.startInSetupSetupTab(to)
        FlatInSetupSetupTab.addPersona(to, persona)
        FlatInSetupSetupTab.addHarness(to, harness)
        FlatInSetupSetupTab.addModel(to, model)
        from.plan?.let { present { FlatInSetupSetupTab.addPlan(to, it.ordinal) } }
        FlatInSetupSetupTab.addCanMove(to, from.canMove)
        FlatInSetupSetupTab.addTargets(to, from.targets.ordinal)
        FlatInSetupSetupTab.addStart(to, start)
        FlatInSetupSetupTab.addCard(to, card)
        FlatInSetupSetupTab.addQuiet(to, quiet)
        FlatInSetupSetupTab.addPlanSheet(to, planSheet)
        FlatInSetupSetupTab.addMoveSheet(to, moveSheet)
        return FlatInSetupSetupTab.endInSetupSetupTab(to)
    }

    fun inSetupHarness(from: HarnessOfSetup): Int {
        val id = text(from.id)
        val name = from.name?.let { text(it) } ?: 0
        val program = all.programs.inProgramsProgram(from.program)
        FlatInSetupHarness.startInSetupHarness(to)
        FlatInSetupHarness.addId(to, id)
        FlatInSetupHarness.addName(to, name)
        FlatInSetupHarness.addProgram(to, program)
        return FlatInSetupHarness.endInSetupHarness(to)
    }

    fun inSetupModel(from: ModelOfSetup): Int {
        val provider = text(from.provider)
        val model = text(from.model)
        val variantIt = from.variant?.let { text(it) } ?: 0
        val serviceTier = from.serviceTier?.let { text(it) } ?: 0
        FlatInSetupModel.startInSetupModel(to)
        FlatInSetupModel.addProvider(to, provider)
        FlatInSetupModel.addModel(to, model)
        FlatInSetupModel.addVariantIt(to, variantIt)
        FlatInSetupModel.addServiceTier(to, serviceTier)
        return FlatInSetupModel.endInSetupModel(to)
    }

    fun inSetupStart(from: StartOfSetup): Int {
        val itsTo = inSetupHarness(from.to)
        val state = inSetupStartState(from.state)
        FlatInSetupStart.startInSetupStart(to)
        FlatInSetupStart.addTo(to, itsTo)
        FlatInSetupStart.addState(to, state)
        return FlatInSetupStart.endInSetupStart(to)
    }

    fun inSetupStartState(from: StartStateOfSetup): Int = when (from) {
        is StartStateOfSetup.OnItsWay -> {
            FlatInSetupStartState.startInSetupStartState(to)
            FlatInSetupStartState.addVariant(to, FlatInSetupStartStateVariant.OnItsWay)
            FlatInSetupStartState.addOnItsWay(to, from.onItsWay.ordinal)
            FlatInSetupStartState.endInSetupStartState(to)
        }
        is StartStateOfSetup.Trouble -> {
            val trouble = inSetupTrouble(from.trouble)
            FlatInSetupStartState.startInSetupStartState(to)
            FlatInSetupStartState.addVariant(to, FlatInSetupStartStateVariant.Trouble)
            FlatInSetupStartState.addTrouble(to, trouble)
            FlatInSetupStartState.endInSetupStartState(to)
        }
    }

    fun inSetupTrouble(from: TroubleOfSetup): Int = when (from) {
        is TroubleOfSetup.Refused -> {
            val refusal = inSetupRefusal(from.refusal)
            FlatInSetupTrouble.startInSetupTrouble(to)
            FlatInSetupTrouble.addVariant(to, FlatInSetupTroubleVariant.Refused)
            FlatInSetupTrouble.addRefusal(to, refusal)
            FlatInSetupTrouble.endInSetupTrouble(to)
        }
        TroubleOfSetup.NotSent -> {
            FlatInSetupTrouble.startInSetupTrouble(to)
            FlatInSetupTrouble.addVariant(to, FlatInSetupTroubleVariant.NotSent)
            FlatInSetupTrouble.endInSetupTrouble(to)
        }
        TroubleOfSetup.NotKnown -> {
            FlatInSetupTrouble.startInSetupTrouble(to)
            FlatInSetupTrouble.addVariant(to, FlatInSetupTroubleVariant.NotKnown)
            FlatInSetupTrouble.endInSetupTrouble(to)
        }
    }

    fun inSetupRefusal(from: RefusalOfSetup): Int = when (from) {
        RefusalOfSetup.FonsoMoves -> {
            FlatInSetupRefusal.startInSetupRefusal(to)
            FlatInSetupRefusal.addVariant(to, FlatInSetupRefusalVariant.FonsoMoves)
            FlatInSetupRefusal.endInSetupRefusal(to)
        }
        RefusalOfSetup.Storage -> {
            FlatInSetupRefusal.startInSetupRefusal(to)
            FlatInSetupRefusal.addVariant(to, FlatInSetupRefusalVariant.Storage)
            FlatInSetupRefusal.endInSetupRefusal(to)
        }
        is RefusalOfSetup.Code -> {
            val code = text(from.code)
            FlatInSetupRefusal.startInSetupRefusal(to)
            FlatInSetupRefusal.addVariant(to, FlatInSetupRefusalVariant.Code)
            FlatInSetupRefusal.addCode(to, code)
            FlatInSetupRefusal.endInSetupRefusal(to)
        }
    }

    fun inSetupMoveCard(from: MoveCardOfSetup): Int {
        val switchIt = text(from.switch)
        val itsTo = inSetupHarness(from.to)
        val state = inSetupMoveState(from.state)
        val steps = places(from.steps) { inSetupStep(it) }
        val stopNews = from.stopNews?.let { inSetupStopNews(it) } ?: 0
        FlatInSetupMoveCard.startInSetupMoveCard(to)
        FlatInSetupMoveCard.addSwitchIt(to, switchIt)
        FlatInSetupMoveCard.addTo(to, itsTo)
        FlatInSetupMoveCard.addState(to, state)
        FlatInSetupMoveCard.addSteps(to, steps)
        FlatInSetupMoveCard.addCanStop(to, from.canStop)
        from.stop?.let { present { FlatInSetupMoveCard.addStop(to, it.ordinal) } }
        FlatInSetupMoveCard.addStopNews(to, stopNews)
        FlatInSetupMoveCard.addCanTryAgain(to, from.canTryAgain)
        return FlatInSetupMoveCard.endInSetupMoveCard(to)
    }

    fun inSetupMoveState(from: MoveStateOfSetup): Int = when (from) {
        MoveStateOfSetup.Moves -> {
            FlatInSetupMoveState.startInSetupMoveState(to)
            FlatInSetupMoveState.addVariant(to, FlatInSetupMoveStateVariant.Moves)
            FlatInSetupMoveState.endInSetupMoveState(to)
        }
        MoveStateOfSetup.GoesBack -> {
            FlatInSetupMoveState.startInSetupMoveState(to)
            FlatInSetupMoveState.addVariant(to, FlatInSetupMoveStateVariant.GoesBack)
            FlatInSetupMoveState.endInSetupMoveState(to)
        }
        is MoveStateOfSetup.Stuck -> {
            val says = from.says?.let { text(it) } ?: 0
            FlatInSetupMoveState.startInSetupMoveState(to)
            FlatInSetupMoveState.addVariant(to, FlatInSetupMoveStateVariant.Stuck)
            FlatInSetupMoveState.addSays(to, says)
            FlatInSetupMoveState.endInSetupMoveState(to)
        }
        MoveStateOfSetup.Done -> {
            FlatInSetupMoveState.startInSetupMoveState(to)
            FlatInSetupMoveState.addVariant(to, FlatInSetupMoveStateVariant.Done)
            FlatInSetupMoveState.endInSetupMoveState(to)
        }
        is MoveStateOfSetup.Stopped -> {
            val says = from.says?.let { text(it) } ?: 0
            FlatInSetupMoveState.startInSetupMoveState(to)
            FlatInSetupMoveState.addVariant(to, FlatInSetupMoveStateVariant.Stopped)
            FlatInSetupMoveState.addByPerson(to, from.byPerson)
            from.during?.let { present { FlatInSetupMoveState.addDuring(to, it.ordinal) } }
            FlatInSetupMoveState.addSays(to, says)
            FlatInSetupMoveState.endInSetupMoveState(to)
        }
    }

    fun inSetupStep(from: StepOfSetup): Int {
        val state = inSetupStepState(from.state)
        val count = from.count?.let { pairOfU64AndU64(it) } ?: 0
        FlatInSetupStep.startInSetupStep(to)
        FlatInSetupStep.addName(to, from.name.ordinal)
        FlatInSetupStep.addState(to, state)
        FlatInSetupStep.addCount(to, count)
        return FlatInSetupStep.endInSetupStep(to)
    }

    fun inSetupStepState(from: StepStateOfSetup): Int = when (from) {
        StepStateOfSetup.Done -> {
            FlatInSetupStepState.startInSetupStepState(to)
            FlatInSetupStepState.addVariant(to, FlatInSetupStepStateVariant.Done)
            FlatInSetupStepState.endInSetupStepState(to)
        }
        StepStateOfSetup.Running -> {
            FlatInSetupStepState.startInSetupStepState(to)
            FlatInSetupStepState.addVariant(to, FlatInSetupStepStateVariant.Running)
            FlatInSetupStepState.endInSetupStepState(to)
        }
        is StepStateOfSetup.Waiting -> {
            FlatInSetupStepState.startInSetupStepState(to)
            FlatInSetupStepState.addVariant(to, FlatInSetupStepStateVariant.Waiting)
            from.until?.let { present { FlatInSetupStepState.addUntil(to, it) } }
            from.waitsFor?.let { present { FlatInSetupStepState.addWaitsFor(to, it.ordinal) } }
            FlatInSetupStepState.endInSetupStepState(to)
        }
        StepStateOfSetup.Failed -> {
            FlatInSetupStepState.startInSetupStepState(to)
            FlatInSetupStepState.addVariant(to, FlatInSetupStepStateVariant.Failed)
            FlatInSetupStepState.endInSetupStepState(to)
        }
        StepStateOfSetup.NotYet -> {
            FlatInSetupStepState.startInSetupStepState(to)
            FlatInSetupStepState.addVariant(to, FlatInSetupStepStateVariant.NotYet)
            FlatInSetupStepState.endInSetupStepState(to)
        }
    }

    fun inSetupStopNews(from: StopNewsOfSetup): Int = when (from) {
        StopNewsOfSetup.TooLate -> {
            FlatInSetupStopNews.startInSetupStopNews(to)
            FlatInSetupStopNews.addVariant(to, FlatInSetupStopNewsVariant.TooLate)
            FlatInSetupStopNews.endInSetupStopNews(to)
        }
        is StopNewsOfSetup.Trouble -> {
            val trouble = inSetupTrouble(from.trouble)
            FlatInSetupStopNews.startInSetupStopNews(to)
            FlatInSetupStopNews.addVariant(to, FlatInSetupStopNewsVariant.Trouble)
            FlatInSetupStopNews.addTrouble(to, trouble)
            FlatInSetupStopNews.endInSetupStopNews(to)
        }
    }

    fun inSetupQuietRow(from: QuietRowOfSetup): Int {
        val state = from.state?.let { inSetupQuiet(it) } ?: 0
        val choices = ordinals(from.choices) { it.ordinal }
        val news = from.news?.let { inSetupTrouble(it) } ?: 0
        FlatInSetupQuietRow.startInSetupQuietRow(to)
        FlatInSetupQuietRow.addKind(to, from.kind.ordinal)
        FlatInSetupQuietRow.addState(to, state)
        FlatInSetupQuietRow.addChoices(to, choices)
        FlatInSetupQuietRow.addCanEnd(to, from.canEnd)
        FlatInSetupQuietRow.addIsSending(to, from.isSending)
        FlatInSetupQuietRow.addNews(to, news)
        return FlatInSetupQuietRow.endInSetupQuietRow(to)
    }

    fun inSetupQuiet(from: QuietOfSetup): Int = when (from) {
        is QuietOfSetup.ByPerson -> {
            FlatInSetupQuiet.startInSetupQuiet(to)
            FlatInSetupQuiet.addVariant(to, FlatInSetupQuietVariant.ByPerson)
            from.until?.let { present { FlatInSetupQuiet.addUntil(to, it) } }
            FlatInSetupQuiet.endInSetupQuiet(to)
        }
        is QuietOfSetup.ByItself -> {
            FlatInSetupQuiet.startInSetupQuiet(to)
            FlatInSetupQuiet.addVariant(to, FlatInSetupQuietVariant.ByItself)
            FlatInSetupQuiet.addByItselfUntil(to, from.until)
            FlatInSetupQuiet.endInSetupQuiet(to)
        }
        is QuietOfSetup.ForAll -> {
            FlatInSetupQuiet.startInSetupQuiet(to)
            FlatInSetupQuiet.addVariant(to, FlatInSetupQuietVariant.ForAll)
            from.until?.let { present { FlatInSetupQuiet.addUntil(to, it) } }
            FlatInSetupQuiet.endInSetupQuiet(to)
        }
        QuietOfSetup.UntilRestart -> {
            FlatInSetupQuiet.startInSetupQuiet(to)
            FlatInSetupQuiet.addVariant(to, FlatInSetupQuietVariant.UntilRestart)
            FlatInSetupQuiet.endInSetupQuiet(to)
        }
    }

    fun inSetupPlanSheet(from: PlanSheetOfSetup): Int = when (from) {
        PlanSheetOfSetup.Reading -> {
            FlatInSetupPlanSheet.startInSetupPlanSheet(to)
            FlatInSetupPlanSheet.addVariant(to, FlatInSetupPlanSheetVariant.Reading)
            FlatInSetupPlanSheet.endInSetupPlanSheet(to)
        }
        PlanSheetOfSetup.Failed -> {
            FlatInSetupPlanSheet.startInSetupPlanSheet(to)
            FlatInSetupPlanSheet.addVariant(to, FlatInSetupPlanSheetVariant.Failed)
            FlatInSetupPlanSheet.endInSetupPlanSheet(to)
        }
        PlanSheetOfSetup.NotOffered -> {
            FlatInSetupPlanSheet.startInSetupPlanSheet(to)
            FlatInSetupPlanSheet.addVariant(to, FlatInSetupPlanSheetVariant.NotOffered)
            FlatInSetupPlanSheet.endInSetupPlanSheet(to)
        }
        PlanSheetOfSetup.Latest -> {
            FlatInSetupPlanSheet.startInSetupPlanSheet(to)
            FlatInSetupPlanSheet.addVariant(to, FlatInSetupPlanSheetVariant.Latest)
            FlatInSetupPlanSheet.endInSetupPlanSheet(to)
        }
        PlanSheetOfSetup.NothingWaits -> {
            FlatInSetupPlanSheet.startInSetupPlanSheet(to)
            FlatInSetupPlanSheet.addVariant(to, FlatInSetupPlanSheetVariant.NothingWaits)
            FlatInSetupPlanSheet.endInSetupPlanSheet(to)
        }
        is PlanSheetOfSetup.Waits -> {
            val plan = inSetupPlan(from.plan)
            FlatInSetupPlanSheet.startInSetupPlanSheet(to)
            FlatInSetupPlanSheet.addVariant(to, FlatInSetupPlanSheetVariant.Waits)
            FlatInSetupPlanSheet.addPlan(to, plan)
            FlatInSetupPlanSheet.endInSetupPlanSheet(to)
        }
    }

    fun inSetupPlan(from: PlanOfSetup): Int {
        val begins = from.begins?.let { inSetupBegins(it) } ?: 0
        val changes = inSetupPlanChanges(from.changes)
        val seesNow = from.seesNow?.let { inSetupModel(it) } ?: 0
        val buttons = ordinals(from.buttons) { it.ordinal }
        val news = from.news?.let { inSetupPlanNews(it) } ?: 0
        FlatInSetupPlan.startInSetupPlan(to)
        from.generation?.let { present { FlatInSetupPlan.addGeneration(to, it) } }
        FlatInSetupPlan.addBegins(to, begins)
        FlatInSetupPlan.addChanges(to, changes)
        FlatInSetupPlan.addIsInternal(to, from.isInternal)
        FlatInSetupPlan.addSeesNow(to, seesNow)
        FlatInSetupPlan.addButtons(to, buttons)
        FlatInSetupPlan.addCanTap(to, from.canTap)
        FlatInSetupPlan.addCannotWait(to, from.cannotWait)
        FlatInSetupPlan.addMayLoseThinking(to, from.mayLoseThinking)
        FlatInSetupPlan.addIsWorking(to, from.isWorking)
        from.tap?.let { present { FlatInSetupPlan.addTap(to, it.ordinal) } }
        FlatInSetupPlan.addNews(to, news)
        return FlatInSetupPlan.endInSetupPlan(to)
    }

    fun inSetupBegins(from: BeginsOfSetup): Int = when (from) {
        is BeginsOfSetup.AtRebuild -> {
            val also = from.also?.let { inSetupAlso(it) } ?: 0
            FlatInSetupBegins.startInSetupBegins(to)
            FlatInSetupBegins.addVariant(to, FlatInSetupBeginsVariant.AtRebuild)
            FlatInSetupBegins.addAlso(to, also)
            FlatInSetupBegins.endInSetupBegins(to)
        }
        BeginsOfSetup.AtReduction -> {
            FlatInSetupBegins.startInSetupBegins(to)
            FlatInSetupBegins.addVariant(to, FlatInSetupBeginsVariant.AtReduction)
            FlatInSetupBegins.endInSetupBegins(to)
        }
        BeginsOfSetup.CannotWait -> {
            FlatInSetupBegins.startInSetupBegins(to)
            FlatInSetupBegins.addVariant(to, FlatInSetupBeginsVariant.CannotWait)
            FlatInSetupBegins.endInSetupBegins(to)
        }
        is BeginsOfSetup.WithNextMessage -> {
            FlatInSetupBegins.startInSetupBegins(to)
            FlatInSetupBegins.addVariant(to, FlatInSetupBeginsVariant.WithNextMessage)
            FlatInSetupBegins.addAfterThisTurn(to, from.afterThisTurn)
            FlatInSetupBegins.endInSetupBegins(to)
        }
    }

    fun inSetupAlso(from: AlsoOfSetup): Int {
        FlatInSetupAlso.startInSetupAlso(to)
        FlatInSetupAlso.addAfter(to, from.after)
        FlatInSetupAlso.addAtReduction(to, from.atReduction)
        return FlatInSetupAlso.endInSetupAlso(to)
    }

    fun inSetupPlanChanges(from: PlanChangesOfSetup): Int {
        val model = from.model?.let { pairOfInSetupModelAndInSetupModel(it) } ?: 0
        val tools = places(from.tools) { inSetupToolChange(it) }
        val instructions = places(from.instructions) { inSetupTextChange(it) }
        FlatInSetupPlanChanges.startInSetupPlanChanges(to)
        FlatInSetupPlanChanges.addModel(to, model)
        FlatInSetupPlanChanges.addTools(to, tools)
        FlatInSetupPlanChanges.addInstructions(to, instructions)
        FlatInSetupPlanChanges.addNotices(to, from.notices)
        return FlatInSetupPlanChanges.endInSetupPlanChanges(to)
    }

    fun inSetupToolChange(from: ToolChangeOfSetup): Int {
        val name = text(from.name)
        val module = from.module?.let { text(it) } ?: 0
        val words = from.words?.let { pairOfTextAndText(it) } ?: 0
        FlatInSetupToolChange.startInSetupToolChange(to)
        FlatInSetupToolChange.addName(to, name)
        FlatInSetupToolChange.addModule(to, module)
        FlatInSetupToolChange.addChange(to, from.change.ordinal)
        FlatInSetupToolChange.addWords(to, words)
        return FlatInSetupToolChange.endInSetupToolChange(to)
    }

    fun inSetupTextChange(from: TextChangeOfSetup): Int {
        val part = inSetupTextPart(from.part)
        val module = from.module?.let { text(it) } ?: 0
        val lines = from.lines?.let { places(it, evenIfEmpty = true) { inSetupLine(it) } } ?: 0
        FlatInSetupTextChange.startInSetupTextChange(to)
        FlatInSetupTextChange.addPart(to, part)
        FlatInSetupTextChange.addModule(to, module)
        FlatInSetupTextChange.addChange(to, from.change.ordinal)
        FlatInSetupTextChange.addLines(to, lines)
        FlatInSetupTextChange.addIsCut(to, from.isCut)
        return FlatInSetupTextChange.endInSetupTextChange(to)
    }

    fun inSetupTextPart(from: TextPartOfSetup): Int = when (from) {
        TextPartOfSetup.OfThisFonso -> {
            FlatInSetupTextPart.startInSetupTextPart(to)
            FlatInSetupTextPart.addVariant(to, FlatInSetupTextPartVariant.OfThisFonso)
            FlatInSetupTextPart.endInSetupTextPart(to)
        }
        is TextPartOfSetup.Titled -> {
            val title = text(from.title)
            FlatInSetupTextPart.startInSetupTextPart(to)
            FlatInSetupTextPart.addVariant(to, FlatInSetupTextPartVariant.Titled)
            FlatInSetupTextPart.addTitle(to, title)
            FlatInSetupTextPart.endInSetupTextPart(to)
        }
        TextPartOfSetup.Other -> {
            FlatInSetupTextPart.startInSetupTextPart(to)
            FlatInSetupTextPart.addVariant(to, FlatInSetupTextPartVariant.Other)
            FlatInSetupTextPart.endInSetupTextPart(to)
        }
    }

    fun inSetupLine(from: LineOfSetup): Int = when (from) {
        is LineOfSetup.Before -> {
            val text = text(from.text)
            FlatInSetupLine.startInSetupLine(to)
            FlatInSetupLine.addVariant(to, FlatInSetupLineVariant.Before)
            FlatInSetupLine.addText(to, text)
            FlatInSetupLine.endInSetupLine(to)
        }
        is LineOfSetup.After -> {
            val text = text(from.text)
            FlatInSetupLine.startInSetupLine(to)
            FlatInSetupLine.addVariant(to, FlatInSetupLineVariant.After)
            FlatInSetupLine.addText(to, text)
            FlatInSetupLine.endInSetupLine(to)
        }
    }

    fun inSetupPlanNews(from: PlanNewsOfSetup): Int = when (from) {
        PlanNewsOfSetup.Replaced -> {
            FlatInSetupPlanNews.startInSetupPlanNews(to)
            FlatInSetupPlanNews.addVariant(to, FlatInSetupPlanNewsVariant.Replaced)
            FlatInSetupPlanNews.endInSetupPlanNews(to)
        }
        PlanNewsOfSetup.CannotWaitNow -> {
            FlatInSetupPlanNews.startInSetupPlanNews(to)
            FlatInSetupPlanNews.addVariant(to, FlatInSetupPlanNewsVariant.CannotWaitNow)
            FlatInSetupPlanNews.endInSetupPlanNews(to)
        }
        is PlanNewsOfSetup.Trouble -> {
            val trouble = inSetupTrouble(from.trouble)
            FlatInSetupPlanNews.startInSetupPlanNews(to)
            FlatInSetupPlanNews.addVariant(to, FlatInSetupPlanNewsVariant.Trouble)
            FlatInSetupPlanNews.addTrouble(to, trouble)
            FlatInSetupPlanNews.endInSetupPlanNews(to)
        }
    }

    fun inSetupMoveSheet(from: MoveSheetOfSetup): Int = when (from) {
        is MoveSheetOfSetup.Harnesses -> {
            val targets = places(from.targets) { inSetupTarget(it) }
            FlatInSetupMoveSheet.startInSetupMoveSheet(to)
            FlatInSetupMoveSheet.addVariant(to, FlatInSetupMoveSheetVariant.Harnesses)
            FlatInSetupMoveSheet.addTargets(to, targets)
            FlatInSetupMoveSheet.endInSetupMoveSheet(to)
        }
        is MoveSheetOfSetup.Models -> {
            val itsTo = inSetupHarness(from.to)
            val models = from.models?.let { inSetupModelList(it) } ?: 0
            FlatInSetupMoveSheet.startInSetupMoveSheet(to)
            FlatInSetupMoveSheet.addVariant(to, FlatInSetupMoveSheetVariant.Models)
            FlatInSetupMoveSheet.addTo(to, itsTo)
            FlatInSetupMoveSheet.addModels(to, models)
            FlatInSetupMoveSheet.endInSetupMoveSheet(to)
        }
        is MoveSheetOfSetup.Question -> {
            val question = inSetupMoveQuestion(from.question)
            FlatInSetupMoveSheet.startInSetupMoveSheet(to)
            FlatInSetupMoveSheet.addVariant(to, FlatInSetupMoveSheetVariant.Question)
            FlatInSetupMoveSheet.addQuestion(to, question)
            FlatInSetupMoveSheet.endInSetupMoveSheet(to)
        }
    }

    fun inSetupTarget(from: TargetOfSetup): Int {
        val harness = inSetupHarness(from.harness)
        val module = text(from.module)
        val offer = inSetupOffered(from.offer)
        FlatInSetupTarget.startInSetupTarget(to)
        FlatInSetupTarget.addHarness(to, harness)
        FlatInSetupTarget.addModule(to, module)
        FlatInSetupTarget.addOffer(to, offer)
        return FlatInSetupTarget.endInSetupTarget(to)
    }

    fun inSetupOffered(from: OfferedOfSetup): Int = when (from) {
        is OfferedOfSetup.Yes -> {
            val history = inSetupHistory(from.history)
            val notice = from.notice?.let { text(it) } ?: 0
            FlatInSetupOffered.startInSetupOffered(to)
            FlatInSetupOffered.addVariant(to, FlatInSetupOfferedVariant.Yes)
            FlatInSetupOffered.addHistory(to, history)
            FlatInSetupOffered.addNotice(to, notice)
            FlatInSetupOffered.endInSetupOffered(to)
        }
        is OfferedOfSetup.No -> {
            val why = inSetupWhyNot(from.why)
            FlatInSetupOffered.startInSetupOffered(to)
            FlatInSetupOffered.addVariant(to, FlatInSetupOfferedVariant.No)
            FlatInSetupOffered.addWhy(to, why)
            FlatInSetupOffered.endInSetupOffered(to)
        }
    }

    fun inSetupHistory(from: HistoryOfSetup): Int = when (from) {
        is HistoryOfSetup.Copied -> {
            FlatInSetupHistory.startInSetupHistory(to)
            FlatInSetupHistory.addVariant(to, FlatInSetupHistoryVariant.Copied)
            FlatInSetupHistory.addWayBack(to, from.wayBack.ordinal)
            FlatInSetupHistory.endInSetupHistory(to)
        }
        HistoryOfSetup.StaysBehind -> {
            FlatInSetupHistory.startInSetupHistory(to)
            FlatInSetupHistory.addVariant(to, FlatInSetupHistoryVariant.StaysBehind)
            FlatInSetupHistory.endInSetupHistory(to)
        }
    }

    fun inSetupWhyNot(from: WhyNotOfSetup): Int = when (from) {
        WhyNotOfSetup.RunsOnIt -> {
            FlatInSetupWhyNot.startInSetupWhyNot(to)
            FlatInSetupWhyNot.addVariant(to, FlatInSetupWhyNotVariant.RunsOnIt)
            FlatInSetupWhyNot.endInSetupWhyNot(to)
        }
        WhyNotOfSetup.NotSupported -> {
            FlatInSetupWhyNot.startInSetupWhyNot(to)
            FlatInSetupWhyNot.addVariant(to, FlatInSetupWhyNotVariant.NotSupported)
            FlatInSetupWhyNot.endInSetupWhyNot(to)
        }
        is WhyNotOfSetup.NotReady -> {
            val services = places(from.services) { text(it) }
            FlatInSetupWhyNot.startInSetupWhyNot(to)
            FlatInSetupWhyNot.addVariant(to, FlatInSetupWhyNotVariant.NotReady)
            FlatInSetupWhyNot.addServices(to, services)
            FlatInSetupWhyNot.endInSetupWhyNot(to)
        }
        WhyNotOfSetup.FonsoMoves -> {
            FlatInSetupWhyNot.startInSetupWhyNot(to)
            FlatInSetupWhyNot.addVariant(to, FlatInSetupWhyNotVariant.FonsoMoves)
            FlatInSetupWhyNot.endInSetupWhyNot(to)
        }
        WhyNotOfSetup.HistoryCannotLeave -> {
            FlatInSetupWhyNot.startInSetupWhyNot(to)
            FlatInSetupWhyNot.addVariant(to, FlatInSetupWhyNotVariant.HistoryCannotLeave)
            FlatInSetupWhyNot.endInSetupWhyNot(to)
        }
        WhyNotOfSetup.HistoryCannotArrive -> {
            FlatInSetupWhyNot.startInSetupWhyNot(to)
            FlatInSetupWhyNot.addVariant(to, FlatInSetupWhyNotVariant.HistoryCannotArrive)
            FlatInSetupWhyNot.endInSetupWhyNot(to)
        }
        WhyNotOfSetup.HistoryUnreadable -> {
            FlatInSetupWhyNot.startInSetupWhyNot(to)
            FlatInSetupWhyNot.addVariant(to, FlatInSetupWhyNotVariant.HistoryUnreadable)
            FlatInSetupWhyNot.endInSetupWhyNot(to)
        }
        WhyNotOfSetup.MemoryCannotFollow -> {
            FlatInSetupWhyNot.startInSetupWhyNot(to)
            FlatInSetupWhyNot.addVariant(to, FlatInSetupWhyNotVariant.MemoryCannotFollow)
            FlatInSetupWhyNot.endInSetupWhyNot(to)
        }
        WhyNotOfSetup.Other -> {
            FlatInSetupWhyNot.startInSetupWhyNot(to)
            FlatInSetupWhyNot.addVariant(to, FlatInSetupWhyNotVariant.Other)
            FlatInSetupWhyNot.endInSetupWhyNot(to)
        }
    }

    fun inSetupModelList(from: ModelListOfSetup): Int = when (from) {
        is ModelListOfSetup.Models -> {
            val models = places(from.models) { inSetupModel(it) }
            FlatInSetupModelList.startInSetupModelList(to)
            FlatInSetupModelList.addVariant(to, FlatInSetupModelListVariant.Models)
            FlatInSetupModelList.addModels(to, models)
            FlatInSetupModelList.endInSetupModelList(to)
        }
        is ModelListOfSetup.NothingToChoose -> {
            val why = all.programs.inProgramsModelsWhy(from.why)
            FlatInSetupModelList.startInSetupModelList(to)
            FlatInSetupModelList.addVariant(to, FlatInSetupModelListVariant.NothingToChoose)
            FlatInSetupModelList.addWhy(to, why)
            FlatInSetupModelList.endInSetupModelList(to)
        }
        ModelListOfSetup.Failed -> {
            FlatInSetupModelList.startInSetupModelList(to)
            FlatInSetupModelList.addVariant(to, FlatInSetupModelListVariant.Failed)
            FlatInSetupModelList.endInSetupModelList(to)
        }
    }

    fun inSetupMoveQuestion(from: MoveQuestionOfSetup): Int {
        val itsTo = inSetupHarness(from.to)
        val model = inSetupModel(from.model)
        val history = inSetupHistory(from.history)
        val notice = from.notice?.let { text(it) } ?: 0
        FlatInSetupMoveQuestion.startInSetupMoveQuestion(to)
        FlatInSetupMoveQuestion.addId(to, from.id.number)
        FlatInSetupMoveQuestion.addTo(to, itsTo)
        FlatInSetupMoveQuestion.addModel(to, model)
        FlatInSetupMoveQuestion.addHistory(to, history)
        FlatInSetupMoveQuestion.addNotice(to, notice)
        FlatInSetupMoveQuestion.addHasChanged(to, from.hasChanged)
        FlatInSetupMoveQuestion.addCanConfirm(to, from.canConfirm)
        return FlatInSetupMoveQuestion.endInSetupMoveQuestion(to)
    }

    fun inSetupMoveExplanation(from: MoveExplanationOfSetup): Int {
        val says = all.sentences.inSentencesSentence(from.says)
        val help = from.help?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInSetupMoveExplanation.startInSetupMoveExplanation(to)
        FlatInSetupMoveExplanation.addSays(to, says)
        FlatInSetupMoveExplanation.addHelp(to, help)
        return FlatInSetupMoveExplanation.endInSetupMoveExplanation(to)
    }

    fun inSetupZone(from: ZoneOfSetup): Int {
        val changes = places(from.changes) { inSetupZoneChange(it) }
        FlatInSetupZone.startInSetupZone(to)
        FlatInSetupZone.addOffset(to, from.offset)
        FlatInSetupZone.addChanges(to, changes)
        return FlatInSetupZone.endInSetupZone(to)
    }

    fun inSetupZoneChange(from: ZoneChangeOfSetup): Int {
        FlatInSetupZoneChange.startInSetupZoneChange(to)
        FlatInSetupZoneChange.addAt(to, from.at)
        FlatInSetupZoneChange.addOffset(to, from.offset)
        return FlatInSetupZoneChange.endInSetupZoneChange(to)
    }

    private fun pairOfInSetupModelAndInSetupModel(from: Pair<ModelOfSetup, ModelOfSetup>): Int {
        val first = inSetupModel(from.first)
        val second = inSetupModel(from.second)
        FlatPairOfInSetupModelAndInSetupModel.startPairOfInSetupModelAndInSetupModel(to)
        FlatPairOfInSetupModelAndInSetupModel.addFirst(to, first)
        FlatPairOfInSetupModelAndInSetupModel.addSecond(to, second)
        return FlatPairOfInSetupModelAndInSetupModel.endPairOfInSetupModelAndInSetupModel(to)
    }

    private fun pairOfTextAndText(from: Pair<String, String>): Int {
        val first = text(from.first)
        val second = text(from.second)
        FlatPairOfTextAndText.startPairOfTextAndText(to)
        FlatPairOfTextAndText.addFirst(to, first)
        FlatPairOfTextAndText.addSecond(to, second)
        return FlatPairOfTextAndText.endPairOfTextAndText(to)
    }

    private fun pairOfU64AndU64(from: Pair<Long, Long>): Int {
        FlatPairOfU64AndU64.startPairOfU64AndU64(to)
        FlatPairOfU64AndU64.addFirst(to, from.first)
        FlatPairOfU64AndU64.addSecond(to, from.second)
        return FlatPairOfU64AndU64.endPairOfU64AndU64(to)
    }
}
