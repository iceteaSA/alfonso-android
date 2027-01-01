// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.Activity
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

/** Each function puts one value into the buffer and returns its place there. */
internal class WireDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun vaultCode(from: VaultCode): Int = when (from) {
        VaultCode.ApprovalInvalid -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.ApprovalInvalid)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.PhoneNotRegistered -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.PhoneNotRegistered)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.PhoneNotAttested -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.PhoneNotAttested)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.PhoneKeyConflict -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.PhoneKeyConflict)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.ApprovalKeyUnproven -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.ApprovalKeyUnproven)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.PairingUnavailable -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.PairingUnavailable)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.StoreError -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.StoreError)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.NotFound -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.NotFound)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.PhoneAccessOff -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.PhoneAccessOff)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.SyncNotReady -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.SyncNotReady)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.LocalProgramsDisabled -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.LocalProgramsDisabled)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.HomeElsewhere -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.HomeElsewhere)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.SetupIncomplete -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.SetupIncomplete)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.RemoteSetupIncomplete -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.RemoteSetupIncomplete)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.AlreadyDecided -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.AlreadyDecided)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.Expired -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.Expired)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.StatementChanged -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.StatementChanged)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.PrincipalNotEnrolled -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.PrincipalNotEnrolled)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.EnrollmentNameInUse -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.EnrollmentNameInUse)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.EnrollmentNameHasGrants -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.EnrollmentNameHasGrants)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.GrantConflict -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.GrantConflict)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.CredentialReplaced -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.CredentialReplaced)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.GrantRevocationsPending -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.GrantRevocationsPending)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.LimitExceeded -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.LimitExceeded)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.InvalidParams -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.InvalidParams)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.UnknownMethod -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.UnknownMethod)
            FlatVaultCode.endVaultCode(to)
        }
        is VaultCode.Other -> {
            val word = text(from.word)
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.Other)
            FlatVaultCode.addWord(to, word)
            FlatVaultCode.endVaultCode(to)
        }
    }

    fun personIs(from: PersonIs): Int = when (from) {
        is PersonIs.InFront -> {
            val chatOf = from.chatOf?.let { text(it) } ?: 0
            FlatPersonIs.startPersonIs(to)
            FlatPersonIs.addVariant(to, FlatPersonIsVariant.InFront)
            FlatPersonIs.addChatOf(to, chatOf)
            FlatPersonIs.endPersonIs(to)
        }
        PersonIs.InBack -> {
            FlatPersonIs.startPersonIs(to)
            FlatPersonIs.addVariant(to, FlatPersonIsVariant.InBack)
            FlatPersonIs.endPersonIs(to)
        }
        PersonIs.Locked -> {
            FlatPersonIs.startPersonIs(to)
            FlatPersonIs.addVariant(to, FlatPersonIsVariant.Locked)
            FlatPersonIs.endPersonIs(to)
        }
    }

    fun personaIdentity(from: PersonaIdentity): Int {
        val id = text(from.id)
        val version = from.version?.let { text(it) } ?: 0
        val title = from.title?.let { text(it) } ?: 0
        FlatPersonaIdentity.startPersonaIdentity(to)
        FlatPersonaIdentity.addId(to, id)
        FlatPersonaIdentity.addVersion(to, version)
        FlatPersonaIdentity.addTitle(to, title)
        return FlatPersonaIdentity.endPersonaIdentity(to)
    }

    fun pageOmission(from: PageOmission): Int {
        val path = text(from.path)
        val reason = omissionReason(from.reason)
        FlatPageOmission.startPageOmission(to)
        FlatPageOmission.addPath(to, path)
        FlatPageOmission.addReason(to, reason)
        return FlatPageOmission.endPageOmission(to)
    }

    fun omissionReason(from: OmissionReason): Int = when (from) {
        OmissionReason.Denied -> {
            FlatOmissionReason.startOmissionReason(to)
            FlatOmissionReason.addVariant(to, FlatOmissionReasonVariant.Denied)
            FlatOmissionReason.endOmissionReason(to)
        }
        OmissionReason.Missing -> {
            FlatOmissionReason.startOmissionReason(to)
            FlatOmissionReason.addVariant(to, FlatOmissionReasonVariant.Missing)
            FlatOmissionReason.endOmissionReason(to)
        }
        OmissionReason.NotInAttachment -> {
            FlatOmissionReason.startOmissionReason(to)
            FlatOmissionReason.addVariant(to, FlatOmissionReasonVariant.NotInAttachment)
            FlatOmissionReason.endOmissionReason(to)
        }
        OmissionReason.NotRelative -> {
            FlatOmissionReason.startOmissionReason(to)
            FlatOmissionReason.addVariant(to, FlatOmissionReasonVariant.NotRelative)
            FlatOmissionReason.endOmissionReason(to)
        }
        OmissionReason.OverFileLimit -> {
            FlatOmissionReason.startOmissionReason(to)
            FlatOmissionReason.addVariant(to, FlatOmissionReasonVariant.OverFileLimit)
            FlatOmissionReason.endOmissionReason(to)
        }
        OmissionReason.OverTotalLimit -> {
            FlatOmissionReason.startOmissionReason(to)
            FlatOmissionReason.addVariant(to, FlatOmissionReasonVariant.OverTotalLimit)
            FlatOmissionReason.endOmissionReason(to)
        }
        OmissionReason.OverCountLimit -> {
            FlatOmissionReason.startOmissionReason(to)
            FlatOmissionReason.addVariant(to, FlatOmissionReasonVariant.OverCountLimit)
            FlatOmissionReason.endOmissionReason(to)
        }
        OmissionReason.DepthLimit -> {
            FlatOmissionReason.startOmissionReason(to)
            FlatOmissionReason.addVariant(to, FlatOmissionReasonVariant.DepthLimit)
            FlatOmissionReason.endOmissionReason(to)
        }
        OmissionReason.Deadline -> {
            FlatOmissionReason.startOmissionReason(to)
            FlatOmissionReason.addVariant(to, FlatOmissionReasonVariant.Deadline)
            FlatOmissionReason.endOmissionReason(to)
        }
        OmissionReason.Remote -> {
            FlatOmissionReason.startOmissionReason(to)
            FlatOmissionReason.addVariant(to, FlatOmissionReasonVariant.Remote)
            FlatOmissionReason.endOmissionReason(to)
        }
        OmissionReason.SourceMissing -> {
            FlatOmissionReason.startOmissionReason(to)
            FlatOmissionReason.addVariant(to, FlatOmissionReasonVariant.SourceMissing)
            FlatOmissionReason.endOmissionReason(to)
        }
        OmissionReason.SourceChanged -> {
            FlatOmissionReason.startOmissionReason(to)
            FlatOmissionReason.addVariant(to, FlatOmissionReasonVariant.SourceChanged)
            FlatOmissionReason.endOmissionReason(to)
        }
        OmissionReason.SourceUnavailable -> {
            FlatOmissionReason.startOmissionReason(to)
            FlatOmissionReason.addVariant(to, FlatOmissionReasonVariant.SourceUnavailable)
            FlatOmissionReason.endOmissionReason(to)
        }
        is OmissionReason.Other -> {
            val word = text(from.word)
            FlatOmissionReason.startOmissionReason(to)
            FlatOmissionReason.addVariant(to, FlatOmissionReasonVariant.Other)
            FlatOmissionReason.addWord(to, word)
            FlatOmissionReason.endOmissionReason(to)
        }
    }

    fun personaInfo(from: PersonaInfo): Int {
        val title = from.title?.let { text(it) } ?: 0
        val source = from.source?.let { personaSource(it) } ?: 0
        FlatPersonaInfo.startPersonaInfo(to)
        FlatPersonaInfo.addTitle(to, title)
        FlatPersonaInfo.addSource(to, source)
        return FlatPersonaInfo.endPersonaInfo(to)
    }

    fun personaSource(from: PersonaSource): Int = when (from) {
        PersonaSource.BuiltIn -> {
            FlatPersonaSource.startPersonaSource(to)
            FlatPersonaSource.addVariant(to, FlatPersonaSourceVariant.BuiltIn)
            FlatPersonaSource.endPersonaSource(to)
        }
        is PersonaSource.Package -> {
            val name = text(from.name)
            val version = from.version?.let { text(it) } ?: 0
            FlatPersonaSource.startPersonaSource(to)
            FlatPersonaSource.addVariant(to, FlatPersonaSourceVariant.Package)
            FlatPersonaSource.addName(to, name)
            FlatPersonaSource.addVersion(to, version)
            FlatPersonaSource.endPersonaSource(to)
        }
        PersonaSource.Workspace -> {
            FlatPersonaSource.startPersonaSource(to)
            FlatPersonaSource.addVariant(to, FlatPersonaSourceVariant.Workspace)
            FlatPersonaSource.endPersonaSource(to)
        }
    }

    fun fleetRow(from: FleetRow): Int {
        val agentId = text(from.agentId)
        val project = from.project?.let { project(it) } ?: 0
        val residence = from.residence?.let { session(it) } ?: 0
        val releasedHere = from.releasedHere?.let { releasedHere(it) } ?: 0
        val board = from.board?.let { board(it) } ?: 0
        val activity = activity(from.activity)
        val work = from.work?.let { runningWork(it) } ?: 0
        val unavailableGroups = places(from.unavailableGroups) { rowGroup(it) }
        val holds = places(from.holds) { hold(it) }
        val switchIt = from.switch?.let { harnessSwitch(it) } ?: 0
        val supervisorAgentId = from.supervisorAgentId?.let { text(it) } ?: 0
        val reportsTo = from.reportsTo?.let { reportLink(it) } ?: 0
        val reports = from.reports?.let { places(it, evenIfEmpty = true) { reportLink(it) } } ?: 0
        val seat = from.seat?.let { seat(it) } ?: 0
        val workspace = from.workspace?.let { workspace(it) } ?: 0
        val plan = from.plan?.let { waitingPlan(it) } ?: 0
        val held = from.held?.let { held(it) } ?: 0
        val lastTurnFailed = from.lastTurnFailed?.let { lastTurnFailed(it) } ?: 0
        val leftOut = places(from.leftOut) { text(it) }
        FlatFleetRow.startFleetRow(to)
        FlatFleetRow.addAgentId(to, agentId)
        FlatFleetRow.addProject(to, project)
        FlatFleetRow.addResidence(to, residence)
        FlatFleetRow.addReleasedHere(to, releasedHere)
        FlatFleetRow.addBoard(to, board)
        from.latestActivityMs?.let { present { FlatFleetRow.addLatestActivityMs(to, it) } }
        from.pendingAskCount?.let { present { FlatFleetRow.addPendingAskCount(to, it) } }
        from.unreadNoticeCount?.let { present { FlatFleetRow.addUnreadNoticeCount(to, it) } }
        FlatFleetRow.addActivity(to, activity)
        from.activityAtMs?.let { present { FlatFleetRow.addActivityAtMs(to, it) } }
        FlatFleetRow.addWork(to, work)
        FlatFleetRow.addUnavailableGroups(to, unavailableGroups)
        FlatFleetRow.addHolds(to, holds)
        FlatFleetRow.addSwitchIt(to, switchIt)
        FlatFleetRow.addSupervisorAgentId(to, supervisorAgentId)
        FlatFleetRow.addReportsTo(to, reportsTo)
        FlatFleetRow.addReports(to, reports)
        FlatFleetRow.addSeat(to, seat)
        FlatFleetRow.addWorkspace(to, workspace)
        FlatFleetRow.addPlan(to, plan)
        FlatFleetRow.addHeld(to, held)
        FlatFleetRow.addLastTurnFailed(to, lastTurnFailed)
        FlatFleetRow.addLeftOut(to, leftOut)
        return FlatFleetRow.endFleetRow(to)
    }

    fun project(from: Project): Int {
        val id = text(from.id)
        val name = from.name?.let { text(it) } ?: 0
        val folder = from.folder?.let { text(it) } ?: 0
        val repository = from.repository?.let { repository(it) } ?: 0
        FlatProject.startProject(to)
        FlatProject.addId(to, id)
        FlatProject.addName(to, name)
        FlatProject.addFolder(to, folder)
        FlatProject.addRepository(to, repository)
        return FlatProject.endProject(to)
    }

    fun repository(from: Repository): Int {
        val host = text(from.host)
        val owner = text(from.owner)
        val name = text(from.name)
        FlatRepository.startRepository(to)
        FlatRepository.addHost(to, host)
        FlatRepository.addOwner(to, owner)
        FlatRepository.addName(to, name)
        return FlatRepository.endRepository(to)
    }

    fun session(from: Session): Int {
        val harness = text(from.harness)
        val state = text(from.state)
        val session = from.session?.let { text(it) } ?: 0
        FlatSession.startSession(to)
        FlatSession.addHarness(to, harness)
        FlatSession.addState(to, state)
        FlatSession.addSession(to, session)
        return FlatSession.endSession(to)
    }

    fun releasedHere(from: ReleasedHere): Int {
        val reason = releaseReason(from.reason)
        val holderBox = from.holderBox?.let { text(it) } ?: 0
        FlatReleasedHere.startReleasedHere(to)
        FlatReleasedHere.addAtMs(to, from.atMs)
        FlatReleasedHere.addEndConfirmed(to, from.endConfirmed)
        FlatReleasedHere.addReason(to, reason)
        FlatReleasedHere.addHolderBox(to, holderBox)
        return FlatReleasedHere.endReleasedHere(to)
    }

    fun releaseReason(from: ReleaseReason): Int = when (from) {
        ReleaseReason.HeldElsewhere -> {
            FlatReleaseReason.startReleaseReason(to)
            FlatReleaseReason.addVariant(to, FlatReleaseReasonVariant.HeldElsewhere)
            FlatReleaseReason.endReleaseReason(to)
        }
        ReleaseReason.Moved -> {
            FlatReleaseReason.startReleaseReason(to)
            FlatReleaseReason.addVariant(to, FlatReleaseReasonVariant.Moved)
            FlatReleaseReason.endReleaseReason(to)
        }
        ReleaseReason.Deleted -> {
            FlatReleaseReason.startReleaseReason(to)
            FlatReleaseReason.addVariant(to, FlatReleaseReasonVariant.Deleted)
            FlatReleaseReason.endReleaseReason(to)
        }
        ReleaseReason.Merged -> {
            FlatReleaseReason.startReleaseReason(to)
            FlatReleaseReason.addVariant(to, FlatReleaseReasonVariant.Merged)
            FlatReleaseReason.endReleaseReason(to)
        }
        ReleaseReason.RegistrationLost -> {
            FlatReleaseReason.startReleaseReason(to)
            FlatReleaseReason.addVariant(to, FlatReleaseReasonVariant.RegistrationLost)
            FlatReleaseReason.endReleaseReason(to)
        }
        is ReleaseReason.Other -> {
            val word = text(from.word)
            FlatReleaseReason.startReleaseReason(to)
            FlatReleaseReason.addVariant(to, FlatReleaseReasonVariant.Other)
            FlatReleaseReason.addWord(to, word)
            FlatReleaseReason.endReleaseReason(to)
        }
    }

    fun board(from: Board): Int {
        val statusText = from.statusText?.let { text(it) } ?: 0
        val statusState = from.statusState?.let { text(it) } ?: 0
        val lanes = from.lanes?.let { places(it, evenIfEmpty = true) { laneSummary(it) } } ?: 0
        FlatBoard.startBoard(to)
        FlatBoard.addStatusText(to, statusText)
        FlatBoard.addStatusState(to, statusState)
        from.updatedAtMs?.let { present { FlatBoard.addUpdatedAtMs(to, it) } }
        FlatBoard.addLanes(to, lanes)
        FlatBoard.addTruncated(to, from.truncated)
        return FlatBoard.endBoard(to)
    }

    fun laneSummary(from: LaneSummary): Int {
        val laneId = text(from.laneId)
        val title = text(from.title)
        FlatLaneSummary.startLaneSummary(to)
        FlatLaneSummary.addLaneId(to, laneId)
        FlatLaneSummary.addTitle(to, title)
        FlatLaneSummary.addPending(to, from.pending)
        FlatLaneSummary.addActive(to, from.active)
        FlatLaneSummary.addBlocked(to, from.blocked)
        FlatLaneSummary.addDone(to, from.done)
        FlatLaneSummary.addOnUser(to, from.onUser)
        return FlatLaneSummary.endLaneSummary(to)
    }

    fun activity(from: Activity): Int = when (from) {
        Activity.Busy -> {
            FlatActivity.startActivity(to)
            FlatActivity.addVariant(to, FlatActivityVariant.Busy)
            FlatActivity.endActivity(to)
        }
        Activity.Idle -> {
            FlatActivity.startActivity(to)
            FlatActivity.addVariant(to, FlatActivityVariant.Idle)
            FlatActivity.endActivity(to)
        }
        Activity.Unknown -> {
            FlatActivity.startActivity(to)
            FlatActivity.addVariant(to, FlatActivityVariant.Unknown)
            FlatActivity.endActivity(to)
        }
        is Activity.Other -> {
            val word = text(from.word)
            FlatActivity.startActivity(to)
            FlatActivity.addVariant(to, FlatActivityVariant.Other)
            FlatActivity.addWord(to, word)
            FlatActivity.endActivity(to)
        }
    }

    fun runningWork(from: RunningWork): Int {
        FlatRunningWork.startRunningWork(to)
        FlatRunningWork.addMasons(to, from.masons)
        FlatRunningWork.addSidekicks(to, from.sidekicks)
        FlatRunningWork.addConsults(to, from.consults)
        FlatRunningWork.addCampaigns(to, from.campaigns)
        return FlatRunningWork.endRunningWork(to)
    }

    fun rowGroup(from: RowGroup): Int = when (from) {
        RowGroup.Board -> {
            FlatRowGroup.startRowGroup(to)
            FlatRowGroup.addVariant(to, FlatRowGroupVariant.Board)
            FlatRowGroup.endRowGroup(to)
        }
        RowGroup.Asks -> {
            FlatRowGroup.startRowGroup(to)
            FlatRowGroup.addVariant(to, FlatRowGroupVariant.Asks)
            FlatRowGroup.endRowGroup(to)
        }
        RowGroup.Work -> {
            FlatRowGroup.startRowGroup(to)
            FlatRowGroup.addVariant(to, FlatRowGroupVariant.Work)
            FlatRowGroup.endRowGroup(to)
        }
        is RowGroup.Other -> {
            val word = text(from.word)
            FlatRowGroup.startRowGroup(to)
            FlatRowGroup.addVariant(to, FlatRowGroupVariant.Other)
            FlatRowGroup.addWord(to, word)
            FlatRowGroup.endRowGroup(to)
        }
    }

    fun hold(from: Hold): Int {
        val layer = holdLayer(from.layer)
        val heldBy = places(from.heldBy) { holdClaim(it) }
        FlatHold.startHold(to)
        FlatHold.addLayer(to, layer)
        from.untilMs?.let { present { FlatHold.addUntilMs(to, it) } }
        FlatHold.addHeldBy(to, heldBy)
        return FlatHold.endHold(to)
    }

    fun holdLayer(from: HoldLayer): Int = when (from) {
        HoldLayer.UserFleet -> {
            FlatHoldLayer.startHoldLayer(to)
            FlatHoldLayer.addVariant(to, FlatHoldLayerVariant.UserFleet)
            FlatHoldLayer.endHoldLayer(to)
        }
        HoldLayer.UserAgent -> {
            FlatHoldLayer.startHoldLayer(to)
            FlatHoldLayer.addVariant(to, FlatHoldLayerVariant.UserAgent)
            FlatHoldLayer.endHoldLayer(to)
        }
        HoldLayer.AgentSelf -> {
            FlatHoldLayer.startHoldLayer(to)
            FlatHoldLayer.addVariant(to, FlatHoldLayerVariant.AgentSelf)
            FlatHoldLayer.endHoldLayer(to)
        }
        HoldLayer.MoveHold -> {
            FlatHoldLayer.startHoldLayer(to)
            FlatHoldLayer.addVariant(to, FlatHoldLayerVariant.MoveHold)
            FlatHoldLayer.endHoldLayer(to)
        }
        is HoldLayer.Other -> {
            val word = text(from.word)
            FlatHoldLayer.startHoldLayer(to)
            FlatHoldLayer.addVariant(to, FlatHoldLayerVariant.Other)
            FlatHoldLayer.addWord(to, word)
            FlatHoldLayer.endHoldLayer(to)
        }
    }

    fun holdClaim(from: HoldClaim): Int {
        val claim = holdHolder(from.claim)
        FlatHoldClaim.startHoldClaim(to)
        FlatHoldClaim.addClaim(to, claim)
        from.untilMs?.let { present { FlatHoldClaim.addUntilMs(to, it) } }
        return FlatHoldClaim.endHoldClaim(to)
    }

    fun holdHolder(from: HoldHolder): Int = when (from) {
        HoldHolder.Person -> {
            FlatHoldHolder.startHoldHolder(to)
            FlatHoldHolder.addVariant(to, FlatHoldHolderVariant.Person)
            FlatHoldHolder.endHoldHolder(to)
        }
        HoldHolder.Restart -> {
            FlatHoldHolder.startHoldHolder(to)
            FlatHoldHolder.addVariant(to, FlatHoldHolderVariant.Restart)
            FlatHoldHolder.endHoldHolder(to)
        }
        HoldHolder.Move -> {
            FlatHoldHolder.startHoldHolder(to)
            FlatHoldHolder.addVariant(to, FlatHoldHolderVariant.Move)
            FlatHoldHolder.endHoldHolder(to)
        }
        is HoldHolder.Other -> {
            val word = text(from.word)
            FlatHoldHolder.startHoldHolder(to)
            FlatHoldHolder.addVariant(to, FlatHoldHolderVariant.Other)
            FlatHoldHolder.addWord(to, word)
            FlatHoldHolder.endHoldHolder(to)
        }
    }

    fun harnessSwitch(from: HarnessSwitch): Int {
        val switchId = text(from.switchId)
        val state = switchState(from.state)
        val toHarness = text(from.toHarness)
        FlatHarnessSwitch.startHarnessSwitch(to)
        FlatHarnessSwitch.addSwitchId(to, switchId)
        FlatHarnessSwitch.addState(to, state)
        FlatHarnessSwitch.addToHarness(to, toHarness)
        return FlatHarnessSwitch.endHarnessSwitch(to)
    }

    fun switchState(from: SwitchState): Int = when (from) {
        SwitchState.Running -> {
            FlatSwitchState.startSwitchState(to)
            FlatSwitchState.addVariant(to, FlatSwitchStateVariant.Running)
            FlatSwitchState.endSwitchState(to)
        }
        SwitchState.Done -> {
            FlatSwitchState.startSwitchState(to)
            FlatSwitchState.addVariant(to, FlatSwitchStateVariant.Done)
            FlatSwitchState.endSwitchState(to)
        }
        SwitchState.Aborted -> {
            FlatSwitchState.startSwitchState(to)
            FlatSwitchState.addVariant(to, FlatSwitchStateVariant.Aborted)
            FlatSwitchState.endSwitchState(to)
        }
        SwitchState.Stuck -> {
            FlatSwitchState.startSwitchState(to)
            FlatSwitchState.addVariant(to, FlatSwitchStateVariant.Stuck)
            FlatSwitchState.endSwitchState(to)
        }
        is SwitchState.Other -> {
            val word = text(from.word)
            FlatSwitchState.startSwitchState(to)
            FlatSwitchState.addVariant(to, FlatSwitchStateVariant.Other)
            FlatSwitchState.addWord(to, word)
            FlatSwitchState.endSwitchState(to)
        }
    }

    fun reportLink(from: ReportLink): Int {
        val agentId = text(from.agentId)
        val name = text(from.name)
        FlatReportLink.startReportLink(to)
        FlatReportLink.addAgentId(to, agentId)
        FlatReportLink.addName(to, name)
        return FlatReportLink.endReportLink(to)
    }

    fun seat(from: Seat): Int = when (from) {
        Seat.WorkspaceHead -> {
            FlatSeat.startSeat(to)
            FlatSeat.addVariant(to, FlatSeatVariant.WorkspaceHead)
            FlatSeat.endSeat(to)
        }
        is Seat.Other -> {
            val word = text(from.word)
            FlatSeat.startSeat(to)
            FlatSeat.addVariant(to, FlatSeatVariant.Other)
            FlatSeat.addWord(to, word)
            FlatSeat.endSeat(to)
        }
    }

    fun workspace(from: Workspace): Int {
        val id = text(from.id)
        val name = from.name?.let { text(it) } ?: 0
        FlatWorkspace.startWorkspace(to)
        FlatWorkspace.addId(to, id)
        FlatWorkspace.addName(to, name)
        return FlatWorkspace.endWorkspace(to)
    }

    fun waitingPlan(from: WaitingPlan): Int {
        val applyMode = from.applyMode?.let { applyMode(it) } ?: 0
        val applies = from.applies?.let { planApplies(it) } ?: 0
        FlatWaitingPlan.startWaitingPlan(to)
        FlatWaitingPlan.addPending(to, from.pending)
        from.pendingGeneration?.let { present { FlatWaitingPlan.addPendingGeneration(to, it) } }
        FlatWaitingPlan.addApplyMode(to, applyMode)
        FlatWaitingPlan.addApplies(to, applies)
        from.sinceMs?.let { present { FlatWaitingPlan.addSinceMs(to, it) } }
        from.modelChange?.let { present { FlatWaitingPlan.addModelChange(to, it) } }
        from.internalOnly?.let { present { FlatWaitingPlan.addInternalOnly(to, it) } }
        return FlatWaitingPlan.endWaitingPlan(to)
    }

    fun applyMode(from: ApplyMode): Int = when (from) {
        ApplyMode.FreePoints -> {
            FlatApplyMode.startApplyMode(to)
            FlatApplyMode.addVariant(to, FlatApplyModeVariant.FreePoints)
            FlatApplyMode.endApplyMode(to)
        }
        ApplyMode.NextView -> {
            FlatApplyMode.startApplyMode(to)
            FlatApplyMode.addVariant(to, FlatApplyModeVariant.NextView)
            FlatApplyMode.endApplyMode(to)
        }
        ApplyMode.NextRun -> {
            FlatApplyMode.startApplyMode(to)
            FlatApplyMode.addVariant(to, FlatApplyModeVariant.NextRun)
            FlatApplyMode.endApplyMode(to)
        }
        ApplyMode.Now -> {
            FlatApplyMode.startApplyMode(to)
            FlatApplyMode.addVariant(to, FlatApplyModeVariant.Now)
            FlatApplyMode.endApplyMode(to)
        }
        is ApplyMode.Other -> {
            val word = text(from.word)
            FlatApplyMode.startApplyMode(to)
            FlatApplyMode.addVariant(to, FlatApplyModeVariant.Other)
            FlatApplyMode.addWord(to, word)
            FlatApplyMode.endApplyMode(to)
        }
    }

    fun planApplies(from: PlanApplies): Int = when (from) {
        PlanApplies.Rebuild -> {
            FlatPlanApplies.startPlanApplies(to)
            FlatPlanApplies.addVariant(to, FlatPlanAppliesVariant.Rebuild)
            FlatPlanApplies.endPlanApplies(to)
        }
        PlanApplies.NextRun -> {
            FlatPlanApplies.startPlanApplies(to)
            FlatPlanApplies.addVariant(to, FlatPlanAppliesVariant.NextRun)
            FlatPlanApplies.endPlanApplies(to)
        }
        is PlanApplies.Other -> {
            val word = text(from.word)
            FlatPlanApplies.startPlanApplies(to)
            FlatPlanApplies.addVariant(to, FlatPlanAppliesVariant.Other)
            FlatPlanApplies.addWord(to, word)
            FlatPlanApplies.endPlanApplies(to)
        }
    }

    fun held(from: Held): Int {
        val state = heldState(from.state)
        val code = text(from.code)
        val text = text(from.text)
        val cardId = from.cardId?.let { text(it) } ?: 0
        val admissionReason = from.admissionReason?.let { text(it) } ?: 0
        FlatHeld.startHeld(to)
        FlatHeld.addState(to, state)
        FlatHeld.addCode(to, code)
        FlatHeld.addText(to, text)
        FlatHeld.addCardId(to, cardId)
        FlatHeld.addAdmissionReason(to, admissionReason)
        return FlatHeld.endHeld(to)
    }

    fun heldState(from: HeldState): Int = when (from) {
        HeldState.Waiting -> {
            FlatHeldState.startHeldState(to)
            FlatHeldState.addVariant(to, FlatHeldStateVariant.Waiting)
            FlatHeldState.endHeldState(to)
        }
        HeldState.Failed -> {
            FlatHeldState.startHeldState(to)
            FlatHeldState.addVariant(to, FlatHeldStateVariant.Failed)
            FlatHeldState.endHeldState(to)
        }
        is HeldState.Other -> {
            val word = text(from.word)
            FlatHeldState.startHeldState(to)
            FlatHeldState.addVariant(to, FlatHeldStateVariant.Other)
            FlatHeldState.addWord(to, word)
            FlatHeldState.endHeldState(to)
        }
    }

    fun lastTurnFailed(from: LastTurnFailed): Int {
        val code = from.code?.let { text(it) } ?: 0
        val message = from.message?.let { text(it) } ?: 0
        FlatLastTurnFailed.startLastTurnFailed(to)
        FlatLastTurnFailed.addAtMs(to, from.atMs)
        FlatLastTurnFailed.addInARow(to, from.inARow)
        FlatLastTurnFailed.addCode(to, code)
        FlatLastTurnFailed.addMessage(to, message)
        return FlatLastTurnFailed.endLastTurnFailed(to)
    }
}
