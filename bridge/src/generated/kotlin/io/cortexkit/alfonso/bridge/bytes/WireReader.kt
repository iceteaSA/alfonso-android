// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.Activity
import io.cortexkit.alfonso.bridge.AppPart
import io.cortexkit.alfonso.bridge.ApplyMode
import io.cortexkit.alfonso.bridge.Board
import io.cortexkit.alfonso.bridge.FleetRow
import io.cortexkit.alfonso.bridge.HarnessSwitch
import io.cortexkit.alfonso.bridge.Held
import io.cortexkit.alfonso.bridge.HeldState
import io.cortexkit.alfonso.bridge.Hold
import io.cortexkit.alfonso.bridge.HoldClaim
import io.cortexkit.alfonso.bridge.HoldHolder
import io.cortexkit.alfonso.bridge.HoldLayer
import io.cortexkit.alfonso.bridge.LaneSummary
import io.cortexkit.alfonso.bridge.LastTurnFailed
import io.cortexkit.alfonso.bridge.OmissionReason
import io.cortexkit.alfonso.bridge.PageOmission
import io.cortexkit.alfonso.bridge.PersonIs
import io.cortexkit.alfonso.bridge.PersonaIdentity
import io.cortexkit.alfonso.bridge.PersonaInfo
import io.cortexkit.alfonso.bridge.PersonaSource
import io.cortexkit.alfonso.bridge.PlanApplies
import io.cortexkit.alfonso.bridge.Project
import io.cortexkit.alfonso.bridge.ReleaseReason
import io.cortexkit.alfonso.bridge.ReleasedHere
import io.cortexkit.alfonso.bridge.ReportLink
import io.cortexkit.alfonso.bridge.Repository
import io.cortexkit.alfonso.bridge.RowGroup
import io.cortexkit.alfonso.bridge.RunningWork
import io.cortexkit.alfonso.bridge.Seat
import io.cortexkit.alfonso.bridge.Session
import io.cortexkit.alfonso.bridge.SwitchState
import io.cortexkit.alfonso.bridge.VaultCode
import io.cortexkit.alfonso.bridge.WaitingPlan
import io.cortexkit.alfonso.bridge.Workspace
import io.cortexkit.alfonso.bridge.flat.Activity as FlatActivity
import io.cortexkit.alfonso.bridge.flat.ActivityVariant as FlatActivityVariant
import io.cortexkit.alfonso.bridge.flat.ApplyMode as FlatApplyMode
import io.cortexkit.alfonso.bridge.flat.ApplyModeVariant as FlatApplyModeVariant
import io.cortexkit.alfonso.bridge.flat.Board as FlatBoard
import io.cortexkit.alfonso.bridge.flat.FleetRow as FlatFleetRow
import io.cortexkit.alfonso.bridge.flat.HarnessSwitch as FlatHarnessSwitch
import io.cortexkit.alfonso.bridge.flat.Held as FlatHeld
import io.cortexkit.alfonso.bridge.flat.HeldState as FlatHeldState
import io.cortexkit.alfonso.bridge.flat.HeldStateVariant as FlatHeldStateVariant
import io.cortexkit.alfonso.bridge.flat.Hold as FlatHold
import io.cortexkit.alfonso.bridge.flat.HoldClaim as FlatHoldClaim
import io.cortexkit.alfonso.bridge.flat.HoldHolder as FlatHoldHolder
import io.cortexkit.alfonso.bridge.flat.HoldHolderVariant as FlatHoldHolderVariant
import io.cortexkit.alfonso.bridge.flat.HoldLayer as FlatHoldLayer
import io.cortexkit.alfonso.bridge.flat.HoldLayerVariant as FlatHoldLayerVariant
import io.cortexkit.alfonso.bridge.flat.LaneSummary as FlatLaneSummary
import io.cortexkit.alfonso.bridge.flat.LastTurnFailed as FlatLastTurnFailed
import io.cortexkit.alfonso.bridge.flat.OmissionReason as FlatOmissionReason
import io.cortexkit.alfonso.bridge.flat.OmissionReasonVariant as FlatOmissionReasonVariant
import io.cortexkit.alfonso.bridge.flat.PageOmission as FlatPageOmission
import io.cortexkit.alfonso.bridge.flat.PersonIs as FlatPersonIs
import io.cortexkit.alfonso.bridge.flat.PersonIsVariant as FlatPersonIsVariant
import io.cortexkit.alfonso.bridge.flat.PersonaIdentity as FlatPersonaIdentity
import io.cortexkit.alfonso.bridge.flat.PersonaInfo as FlatPersonaInfo
import io.cortexkit.alfonso.bridge.flat.PersonaSource as FlatPersonaSource
import io.cortexkit.alfonso.bridge.flat.PersonaSourceVariant as FlatPersonaSourceVariant
import io.cortexkit.alfonso.bridge.flat.PlanApplies as FlatPlanApplies
import io.cortexkit.alfonso.bridge.flat.PlanAppliesVariant as FlatPlanAppliesVariant
import io.cortexkit.alfonso.bridge.flat.Project as FlatProject
import io.cortexkit.alfonso.bridge.flat.ReleaseReason as FlatReleaseReason
import io.cortexkit.alfonso.bridge.flat.ReleaseReasonVariant as FlatReleaseReasonVariant
import io.cortexkit.alfonso.bridge.flat.ReleasedHere as FlatReleasedHere
import io.cortexkit.alfonso.bridge.flat.ReportLink as FlatReportLink
import io.cortexkit.alfonso.bridge.flat.Repository as FlatRepository
import io.cortexkit.alfonso.bridge.flat.RowGroup as FlatRowGroup
import io.cortexkit.alfonso.bridge.flat.RowGroupVariant as FlatRowGroupVariant
import io.cortexkit.alfonso.bridge.flat.RunningWork as FlatRunningWork
import io.cortexkit.alfonso.bridge.flat.Seat as FlatSeat
import io.cortexkit.alfonso.bridge.flat.SeatVariant as FlatSeatVariant
import io.cortexkit.alfonso.bridge.flat.Session as FlatSession
import io.cortexkit.alfonso.bridge.flat.SwitchState as FlatSwitchState
import io.cortexkit.alfonso.bridge.flat.SwitchStateVariant as FlatSwitchStateVariant
import io.cortexkit.alfonso.bridge.flat.VaultCode as FlatVaultCode
import io.cortexkit.alfonso.bridge.flat.VaultCodeVariant as FlatVaultCodeVariant
import io.cortexkit.alfonso.bridge.flat.WaitingPlan as FlatWaitingPlan
import io.cortexkit.alfonso.bridge.flat.Workspace as FlatWorkspace

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class WireReader(private val all: DownReader) {
    private val boardLanes = FlatLaneSummary()
    private val fleetRowActivity = FlatActivity()
    private val fleetRowBoard = FlatBoard()
    private val fleetRowHeld = FlatHeld()
    private val fleetRowHolds = FlatHold()
    private val fleetRowLastTurnFailed = FlatLastTurnFailed()
    private val fleetRowPlan = FlatWaitingPlan()
    private val fleetRowProject = FlatProject()
    private val fleetRowReleasedHere = FlatReleasedHere()
    private val fleetRowReports = FlatReportLink()
    private val fleetRowReportsTo = FlatReportLink()
    private val fleetRowResidence = FlatSession()
    private val fleetRowSeat = FlatSeat()
    private val fleetRowSwitchIt = FlatHarnessSwitch()
    private val fleetRowUnavailableGroups = FlatRowGroup()
    private val fleetRowWork = FlatRunningWork()
    private val fleetRowWorkspace = FlatWorkspace()
    private val harnessSwitchState = FlatSwitchState()
    private val heldState = FlatHeldState()
    private val holdClaimClaim = FlatHoldHolder()
    private val holdHeldBy = FlatHoldClaim()
    private val holdLayer = FlatHoldLayer()
    private val pageOmissionReason = FlatOmissionReason()
    private val personaInfoSource = FlatPersonaSource()
    private val projectRepository = FlatRepository()
    private val releasedHereReason = FlatReleaseReason()
    private val waitingPlanApplies = FlatPlanApplies()
    private val waitingPlanApplyMode = FlatApplyMode()

    fun appPart(number: Int): AppPart = AppPart.entries[number]

    fun vaultCode(from: FlatVaultCode): VaultCode = when (val variant = from.variant()) {
        FlatVaultCodeVariant.ApprovalInvalid -> VaultCode.ApprovalInvalid
        FlatVaultCodeVariant.PhoneNotRegistered -> VaultCode.PhoneNotRegistered
        FlatVaultCodeVariant.PhoneNotAttested -> VaultCode.PhoneNotAttested
        FlatVaultCodeVariant.PhoneKeyConflict -> VaultCode.PhoneKeyConflict
        FlatVaultCodeVariant.ApprovalKeyUnproven -> VaultCode.ApprovalKeyUnproven
        FlatVaultCodeVariant.PairingUnavailable -> VaultCode.PairingUnavailable
        FlatVaultCodeVariant.StoreError -> VaultCode.StoreError
        FlatVaultCodeVariant.NotFound -> VaultCode.NotFound
        FlatVaultCodeVariant.PhoneAccessOff -> VaultCode.PhoneAccessOff
        FlatVaultCodeVariant.SyncNotReady -> VaultCode.SyncNotReady
        FlatVaultCodeVariant.LocalProgramsDisabled -> VaultCode.LocalProgramsDisabled
        FlatVaultCodeVariant.HomeElsewhere -> VaultCode.HomeElsewhere
        FlatVaultCodeVariant.SetupIncomplete -> VaultCode.SetupIncomplete
        FlatVaultCodeVariant.RemoteSetupIncomplete -> VaultCode.RemoteSetupIncomplete
        FlatVaultCodeVariant.AlreadyDecided -> VaultCode.AlreadyDecided
        FlatVaultCodeVariant.Expired -> VaultCode.Expired
        FlatVaultCodeVariant.StatementChanged -> VaultCode.StatementChanged
        FlatVaultCodeVariant.PrincipalNotEnrolled -> VaultCode.PrincipalNotEnrolled
        FlatVaultCodeVariant.EnrollmentNameInUse -> VaultCode.EnrollmentNameInUse
        FlatVaultCodeVariant.EnrollmentNameHasGrants -> VaultCode.EnrollmentNameHasGrants
        FlatVaultCodeVariant.GrantConflict -> VaultCode.GrantConflict
        FlatVaultCodeVariant.CredentialReplaced -> VaultCode.CredentialReplaced
        FlatVaultCodeVariant.GrantRevocationsPending -> VaultCode.GrantRevocationsPending
        FlatVaultCodeVariant.LimitExceeded -> VaultCode.LimitExceeded
        FlatVaultCodeVariant.InvalidParams -> VaultCode.InvalidParams
        FlatVaultCodeVariant.UnknownMethod -> VaultCode.UnknownMethod
        FlatVaultCodeVariant.Other -> VaultCode.Other(word = from.word())
        else -> throw BadBytes("VaultCode $variant")
    }

    fun personIs(from: FlatPersonIs): PersonIs = when (val variant = from.variant()) {
        FlatPersonIsVariant.InFront -> PersonIs.InFront(chatOf = from.chatOf())
        FlatPersonIsVariant.InBack -> PersonIs.InBack
        FlatPersonIsVariant.Locked -> PersonIs.Locked
        else -> throw BadBytes("PersonIs $variant")
    }

    fun personaIdentity(from: FlatPersonaIdentity): PersonaIdentity = PersonaIdentity(
        id = from.id(),
        version = from.version(),
        title = from.title(),
    )

    fun pageOmission(from: FlatPageOmission): PageOmission = PageOmission(
        path = from.path(),
        reason = omissionReason(from.reason(pageOmissionReason)),
    )

    fun omissionReason(from: FlatOmissionReason): OmissionReason = when (val variant = from.variant()) {
        FlatOmissionReasonVariant.Denied -> OmissionReason.Denied
        FlatOmissionReasonVariant.Missing -> OmissionReason.Missing
        FlatOmissionReasonVariant.NotInAttachment -> OmissionReason.NotInAttachment
        FlatOmissionReasonVariant.NotRelative -> OmissionReason.NotRelative
        FlatOmissionReasonVariant.OverFileLimit -> OmissionReason.OverFileLimit
        FlatOmissionReasonVariant.OverTotalLimit -> OmissionReason.OverTotalLimit
        FlatOmissionReasonVariant.OverCountLimit -> OmissionReason.OverCountLimit
        FlatOmissionReasonVariant.DepthLimit -> OmissionReason.DepthLimit
        FlatOmissionReasonVariant.Deadline -> OmissionReason.Deadline
        FlatOmissionReasonVariant.Remote -> OmissionReason.Remote
        FlatOmissionReasonVariant.SourceMissing -> OmissionReason.SourceMissing
        FlatOmissionReasonVariant.SourceChanged -> OmissionReason.SourceChanged
        FlatOmissionReasonVariant.SourceUnavailable -> OmissionReason.SourceUnavailable
        FlatOmissionReasonVariant.Other -> OmissionReason.Other(word = from.word())
        else -> throw BadBytes("OmissionReason $variant")
    }

    fun personaInfo(from: FlatPersonaInfo): PersonaInfo = PersonaInfo(
        title = from.title(),
        source = from.source(personaInfoSource)?.let { personaSource(it) },
    )

    fun personaSource(from: FlatPersonaSource): PersonaSource = when (val variant = from.variant()) {
        FlatPersonaSourceVariant.BuiltIn -> PersonaSource.BuiltIn
        FlatPersonaSourceVariant.Package -> PersonaSource.Package(name = from.name(), version = from.version())
        FlatPersonaSourceVariant.Workspace -> PersonaSource.Workspace
        else -> throw BadBytes("PersonaSource $variant")
    }

    fun fleetRow(from: FlatFleetRow): FleetRow = FleetRow(
        agentId = from.agentId(),
        project = from.project(fleetRowProject)?.let { project(it) },
        residence = from.residence(fleetRowResidence)?.let { session(it) },
        releasedHere = from.releasedHere(fleetRowReleasedHere)?.let { releasedHere(it) },
        board = from.board(fleetRowBoard)?.let { board(it) },
        latestActivityMs = if (from.hasLatestActivityMs()) from.latestActivityMs() else null,
        pendingAskCount = if (from.hasPendingAskCount()) from.pendingAskCount() else null,
        unreadNoticeCount = if (from.hasUnreadNoticeCount()) from.unreadNoticeCount() else null,
        activity = activity(from.activity(fleetRowActivity)),
        activityAtMs = if (from.hasActivityAtMs()) from.activityAtMs() else null,
        work = from.work(fleetRowWork)?.let { runningWork(it) },
        unavailableGroups = list(from.unavailableGroupsLength()) { rowGroup(from.unavailableGroups(fleetRowUnavailableGroups, it)) },
        holds = list(from.holdsLength()) { hold(from.holds(fleetRowHolds, it)) },
        switch = from.switchIt(fleetRowSwitchIt)?.let { harnessSwitch(it) },
        supervisorAgentId = from.supervisorAgentId(),
        reportsTo = from.reportsTo(fleetRowReportsTo)?.let { reportLink(it) },
        reports = if (from.reportsVector() == null) null else list(from.reportsLength()) { reportLink(from.reports(fleetRowReports, it)) },
        seat = from.seat(fleetRowSeat)?.let { seat(it) },
        workspace = from.workspace(fleetRowWorkspace)?.let { workspace(it) },
        plan = from.plan(fleetRowPlan)?.let { waitingPlan(it) },
        held = from.held(fleetRowHeld)?.let { held(it) },
        lastTurnFailed = from.lastTurnFailed(fleetRowLastTurnFailed)?.let { lastTurnFailed(it) },
        leftOut = list(from.leftOutLength()) { from.leftOut(it) },
    )

    fun project(from: FlatProject): Project = Project(
        id = from.id(),
        name = from.name(),
        folder = from.folder(),
        repository = from.repository(projectRepository)?.let { repository(it) },
    )

    fun repository(from: FlatRepository): Repository = Repository(
        host = from.host(),
        owner = from.owner(),
        name = from.name(),
    )

    fun session(from: FlatSession): Session = Session(
        harness = from.harness(),
        state = from.state(),
        session = from.session(),
    )

    fun releasedHere(from: FlatReleasedHere): ReleasedHere = ReleasedHere(
        atMs = from.atMs(),
        endConfirmed = from.endConfirmed(),
        reason = releaseReason(from.reason(releasedHereReason)),
        holderBox = from.holderBox(),
    )

    fun releaseReason(from: FlatReleaseReason): ReleaseReason = when (val variant = from.variant()) {
        FlatReleaseReasonVariant.HeldElsewhere -> ReleaseReason.HeldElsewhere
        FlatReleaseReasonVariant.Moved -> ReleaseReason.Moved
        FlatReleaseReasonVariant.Deleted -> ReleaseReason.Deleted
        FlatReleaseReasonVariant.Merged -> ReleaseReason.Merged
        FlatReleaseReasonVariant.RegistrationLost -> ReleaseReason.RegistrationLost
        FlatReleaseReasonVariant.Other -> ReleaseReason.Other(word = from.word())
        else -> throw BadBytes("ReleaseReason $variant")
    }

    fun board(from: FlatBoard): Board = Board(
        statusText = from.statusText(),
        statusState = from.statusState(),
        updatedAtMs = if (from.hasUpdatedAtMs()) from.updatedAtMs() else null,
        lanes = if (from.lanesVector() == null) null else list(from.lanesLength()) { laneSummary(from.lanes(boardLanes, it)) },
        truncated = from.truncated(),
    )

    fun laneSummary(from: FlatLaneSummary): LaneSummary = LaneSummary(
        laneId = from.laneId(),
        title = from.title(),
        pending = from.pending(),
        active = from.active(),
        blocked = from.blocked(),
        done = from.done(),
        onUser = from.onUser(),
    )

    fun activity(from: FlatActivity): Activity = when (val variant = from.variant()) {
        FlatActivityVariant.Busy -> Activity.Busy
        FlatActivityVariant.Idle -> Activity.Idle
        FlatActivityVariant.Unknown -> Activity.Unknown
        FlatActivityVariant.Other -> Activity.Other(word = from.word())
        else -> throw BadBytes("Activity $variant")
    }

    fun runningWork(from: FlatRunningWork): RunningWork = RunningWork(
        masons = from.masons(),
        sidekicks = from.sidekicks(),
        consults = from.consults(),
        campaigns = from.campaigns(),
    )

    fun rowGroup(from: FlatRowGroup): RowGroup = when (val variant = from.variant()) {
        FlatRowGroupVariant.Board -> RowGroup.Board
        FlatRowGroupVariant.Asks -> RowGroup.Asks
        FlatRowGroupVariant.Work -> RowGroup.Work
        FlatRowGroupVariant.Other -> RowGroup.Other(word = from.word())
        else -> throw BadBytes("RowGroup $variant")
    }

    fun hold(from: FlatHold): Hold = Hold(
        layer = holdLayer(from.layer(holdLayer)),
        untilMs = if (from.hasUntilMs()) from.untilMs() else null,
        heldBy = list(from.heldByLength()) { holdClaim(from.heldBy(holdHeldBy, it)) },
    )

    fun holdLayer(from: FlatHoldLayer): HoldLayer = when (val variant = from.variant()) {
        FlatHoldLayerVariant.UserFleet -> HoldLayer.UserFleet
        FlatHoldLayerVariant.UserAgent -> HoldLayer.UserAgent
        FlatHoldLayerVariant.AgentSelf -> HoldLayer.AgentSelf
        FlatHoldLayerVariant.MoveHold -> HoldLayer.MoveHold
        FlatHoldLayerVariant.Other -> HoldLayer.Other(word = from.word())
        else -> throw BadBytes("HoldLayer $variant")
    }

    fun holdClaim(from: FlatHoldClaim): HoldClaim = HoldClaim(
        claim = holdHolder(from.claim(holdClaimClaim)),
        untilMs = if (from.hasUntilMs()) from.untilMs() else null,
    )

    fun holdHolder(from: FlatHoldHolder): HoldHolder = when (val variant = from.variant()) {
        FlatHoldHolderVariant.Person -> HoldHolder.Person
        FlatHoldHolderVariant.Restart -> HoldHolder.Restart
        FlatHoldHolderVariant.Move -> HoldHolder.Move
        FlatHoldHolderVariant.Other -> HoldHolder.Other(word = from.word())
        else -> throw BadBytes("HoldHolder $variant")
    }

    fun harnessSwitch(from: FlatHarnessSwitch): HarnessSwitch = HarnessSwitch(
        switchId = from.switchId(),
        state = switchState(from.state(harnessSwitchState)),
        toHarness = from.toHarness(),
    )

    fun switchState(from: FlatSwitchState): SwitchState = when (val variant = from.variant()) {
        FlatSwitchStateVariant.Running -> SwitchState.Running
        FlatSwitchStateVariant.Done -> SwitchState.Done
        FlatSwitchStateVariant.Aborted -> SwitchState.Aborted
        FlatSwitchStateVariant.Stuck -> SwitchState.Stuck
        FlatSwitchStateVariant.Other -> SwitchState.Other(word = from.word())
        else -> throw BadBytes("SwitchState $variant")
    }

    fun reportLink(from: FlatReportLink): ReportLink = ReportLink(
        agentId = from.agentId(),
        name = from.name(),
    )

    fun seat(from: FlatSeat): Seat = when (val variant = from.variant()) {
        FlatSeatVariant.WorkspaceHead -> Seat.WorkspaceHead
        FlatSeatVariant.Other -> Seat.Other(word = from.word())
        else -> throw BadBytes("Seat $variant")
    }

    fun workspace(from: FlatWorkspace): Workspace = Workspace(
        id = from.id(),
        name = from.name(),
    )

    fun waitingPlan(from: FlatWaitingPlan): WaitingPlan = WaitingPlan(
        pending = from.pending(),
        pendingGeneration = if (from.hasPendingGeneration()) from.pendingGeneration() else null,
        applyMode = from.applyMode(waitingPlanApplyMode)?.let { applyMode(it) },
        applies = from.applies(waitingPlanApplies)?.let { planApplies(it) },
        sinceMs = if (from.hasSinceMs()) from.sinceMs() else null,
        modelChange = if (from.hasModelChange()) from.modelChange() else null,
        internalOnly = if (from.hasInternalOnly()) from.internalOnly() else null,
    )

    fun applyMode(from: FlatApplyMode): ApplyMode = when (val variant = from.variant()) {
        FlatApplyModeVariant.FreePoints -> ApplyMode.FreePoints
        FlatApplyModeVariant.NextView -> ApplyMode.NextView
        FlatApplyModeVariant.NextRun -> ApplyMode.NextRun
        FlatApplyModeVariant.Now -> ApplyMode.Now
        FlatApplyModeVariant.Other -> ApplyMode.Other(word = from.word())
        else -> throw BadBytes("ApplyMode $variant")
    }

    fun planApplies(from: FlatPlanApplies): PlanApplies = when (val variant = from.variant()) {
        FlatPlanAppliesVariant.Rebuild -> PlanApplies.Rebuild
        FlatPlanAppliesVariant.NextRun -> PlanApplies.NextRun
        FlatPlanAppliesVariant.Other -> PlanApplies.Other(word = from.word())
        else -> throw BadBytes("PlanApplies $variant")
    }

    fun held(from: FlatHeld): Held = Held(
        state = heldState(from.state(heldState)),
        code = from.code(),
        text = from.text(),
        cardId = from.cardId(),
        admissionReason = from.admissionReason(),
    )

    fun heldState(from: FlatHeldState): HeldState = when (val variant = from.variant()) {
        FlatHeldStateVariant.Waiting -> HeldState.Waiting
        FlatHeldStateVariant.Failed -> HeldState.Failed
        FlatHeldStateVariant.Other -> HeldState.Other(word = from.word())
        else -> throw BadBytes("HeldState $variant")
    }

    fun lastTurnFailed(from: FlatLastTurnFailed): LastTurnFailed = LastTurnFailed(
        atMs = from.atMs(),
        inARow = from.inARow(),
        code = from.code(),
        message = from.message(),
    )
}
