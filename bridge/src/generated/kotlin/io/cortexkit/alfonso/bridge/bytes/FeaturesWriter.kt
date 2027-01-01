// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.features.ConnectionsAt as ConnectionsAtOfFeatures
import io.cortexkit.alfonso.bridge.features.Drawn as DrawnOfFeatures
import io.cortexkit.alfonso.bridge.features.Input as InputOfFeatures
import io.cortexkit.alfonso.bridge.features.OnAllComputers as OnAllComputersOfFeatures
import io.cortexkit.alfonso.bridge.features.OnArtifacts as OnArtifactsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnAutomations as OnAutomationsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnBudgets as OnBudgetsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnCatalog as OnCatalogOfFeatures
import io.cortexkit.alfonso.bridge.features.OnComputerDevices as OnComputerDevicesOfFeatures
import io.cortexkit.alfonso.bridge.features.OnConnections as OnConnectionsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnFolders as OnFoldersOfFeatures
import io.cortexkit.alfonso.bridge.features.OnHiring as OnHiringOfFeatures
import io.cortexkit.alfonso.bridge.features.OnHistory as OnHistoryOfFeatures
import io.cortexkit.alfonso.bridge.features.OnJourney as OnJourneyOfFeatures
import io.cortexkit.alfonso.bridge.features.OnMakeup as OnMakeupOfFeatures
import io.cortexkit.alfonso.bridge.features.OnMakeupPreview as OnMakeupPreviewOfFeatures
import io.cortexkit.alfonso.bridge.features.OnProfile as OnProfileOfFeatures
import io.cortexkit.alfonso.bridge.features.OnPrograms as OnProgramsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnProject as OnProjectOfFeatures
import io.cortexkit.alfonso.bridge.features.OnQuotas as OnQuotasOfFeatures
import io.cortexkit.alfonso.bridge.features.OnReach as OnReachOfFeatures
import io.cortexkit.alfonso.bridge.features.OnRecovery as OnRecoveryOfFeatures
import io.cortexkit.alfonso.bridge.features.OnRestore as OnRestoreOfFeatures
import io.cortexkit.alfonso.bridge.features.OnRun as OnRunOfFeatures
import io.cortexkit.alfonso.bridge.features.OnSecrets as OnSecretsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnSetup as OnSetupOfFeatures
import io.cortexkit.alfonso.bridge.features.OnShells as OnShellsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnSignIns as OnSignInsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnVerify as OnVerifyOfFeatures
import io.cortexkit.alfonso.bridge.features.OnWorker as OnWorkerOfFeatures
import io.cortexkit.alfonso.bridge.features.Open as OpenOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenArtifacts as OpenArtifactsOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenCatalog as OpenCatalogOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenComputerDevices as OpenComputerDevicesOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenConnection as OpenConnectionOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenContext as OpenContextOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenHiring as OpenHiringOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenHistory as OpenHistoryOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenJourney as OpenJourneyOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenMail as OpenMailOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenMakeup as OpenMakeupOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenMakeupPreview as OpenMakeupPreviewOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenNotices as OpenNoticesOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenPanel as OpenPanelOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenProfile as OpenProfileOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenPrograms as OpenProgramsOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenProject as OpenProjectOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenQuotas as OpenQuotasOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenReach as OpenReachOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenRecovery as OpenRecoveryOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenRestore as OpenRestoreOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenRun as OpenRunOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenSecrets as OpenSecretsOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenSetup as OpenSetupOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenShells as OpenShellsOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenThread as OpenThreadOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenVerify as OpenVerifyOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenWorker as OpenWorkerOfFeatures
import io.cortexkit.alfonso.bridge.features.Part as PartOfFeatures
import io.cortexkit.alfonso.bridge.features.PlaceToMake as PlaceToMakeOfFeatures
import io.cortexkit.alfonso.bridge.features.ReachAt as ReachAtOfFeatures
import io.cortexkit.alfonso.bridge.features.RefusedMessage as RefusedMessageOfFeatures
import io.cortexkit.alfonso.bridge.features.SignInsAt as SignInsAtOfFeatures
import io.cortexkit.alfonso.bridge.flat.InFeaturesConnectionsAt as FlatInFeaturesConnectionsAt
import io.cortexkit.alfonso.bridge.flat.InFeaturesConnectionsAtVariant as FlatInFeaturesConnectionsAtVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesDrawn as FlatInFeaturesDrawn
import io.cortexkit.alfonso.bridge.flat.InFeaturesInput as FlatInFeaturesInput
import io.cortexkit.alfonso.bridge.flat.InFeaturesInputVariant as FlatInFeaturesInputVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnAllComputers as FlatInFeaturesOnAllComputers
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnAllComputersVariant as FlatInFeaturesOnAllComputersVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnArtifacts as FlatInFeaturesOnArtifacts
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnArtifactsVariant as FlatInFeaturesOnArtifactsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnAutomations as FlatInFeaturesOnAutomations
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnAutomationsVariant as FlatInFeaturesOnAutomationsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnBudgets as FlatInFeaturesOnBudgets
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnBudgetsVariant as FlatInFeaturesOnBudgetsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnCatalog as FlatInFeaturesOnCatalog
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnCatalogVariant as FlatInFeaturesOnCatalogVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnComputerDevices as FlatInFeaturesOnComputerDevices
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnComputerDevicesVariant as FlatInFeaturesOnComputerDevicesVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnConnections as FlatInFeaturesOnConnections
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnConnectionsVariant as FlatInFeaturesOnConnectionsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnFolders as FlatInFeaturesOnFolders
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnFoldersVariant as FlatInFeaturesOnFoldersVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnHiring as FlatInFeaturesOnHiring
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnHiringVariant as FlatInFeaturesOnHiringVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnHistory as FlatInFeaturesOnHistory
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnHistoryVariant as FlatInFeaturesOnHistoryVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnJourney as FlatInFeaturesOnJourney
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnJourneyVariant as FlatInFeaturesOnJourneyVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnMakeup as FlatInFeaturesOnMakeup
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnMakeupPreview as FlatInFeaturesOnMakeupPreview
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnMakeupPreviewVariant as FlatInFeaturesOnMakeupPreviewVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnMakeupVariant as FlatInFeaturesOnMakeupVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnProfile as FlatInFeaturesOnProfile
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnProfileVariant as FlatInFeaturesOnProfileVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnPrograms as FlatInFeaturesOnPrograms
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnProgramsVariant as FlatInFeaturesOnProgramsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnProject as FlatInFeaturesOnProject
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnProjectVariant as FlatInFeaturesOnProjectVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnQuotas as FlatInFeaturesOnQuotas
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnQuotasVariant as FlatInFeaturesOnQuotasVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnReach as FlatInFeaturesOnReach
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnReachVariant as FlatInFeaturesOnReachVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnRecovery as FlatInFeaturesOnRecovery
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnRecoveryVariant as FlatInFeaturesOnRecoveryVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnRestore as FlatInFeaturesOnRestore
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnRestoreVariant as FlatInFeaturesOnRestoreVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnRun as FlatInFeaturesOnRun
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnRunVariant as FlatInFeaturesOnRunVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnSecrets as FlatInFeaturesOnSecrets
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnSecretsVariant as FlatInFeaturesOnSecretsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnSetup as FlatInFeaturesOnSetup
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnSetupVariant as FlatInFeaturesOnSetupVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnShells as FlatInFeaturesOnShells
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnShellsVariant as FlatInFeaturesOnShellsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnSignIns as FlatInFeaturesOnSignIns
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnSignInsVariant as FlatInFeaturesOnSignInsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnVerify as FlatInFeaturesOnVerify
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnVerifyVariant as FlatInFeaturesOnVerifyVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnWorker as FlatInFeaturesOnWorker
import io.cortexkit.alfonso.bridge.flat.InFeaturesOnWorkerVariant as FlatInFeaturesOnWorkerVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpen as FlatInFeaturesOpen
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenArtifacts as FlatInFeaturesOpenArtifacts
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenCatalog as FlatInFeaturesOpenCatalog
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenComputerDevices as FlatInFeaturesOpenComputerDevices
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenConnection as FlatInFeaturesOpenConnection
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenContext as FlatInFeaturesOpenContext
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenHiring as FlatInFeaturesOpenHiring
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenHiringVariant as FlatInFeaturesOpenHiringVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenHistory as FlatInFeaturesOpenHistory
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenJourney as FlatInFeaturesOpenJourney
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenMail as FlatInFeaturesOpenMail
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenMakeup as FlatInFeaturesOpenMakeup
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenMakeupPreview as FlatInFeaturesOpenMakeupPreview
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenNotices as FlatInFeaturesOpenNotices
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenNoticesVariant as FlatInFeaturesOpenNoticesVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenPanel as FlatInFeaturesOpenPanel
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenProfile as FlatInFeaturesOpenProfile
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenPrograms as FlatInFeaturesOpenPrograms
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenProject as FlatInFeaturesOpenProject
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenQuotas as FlatInFeaturesOpenQuotas
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenReach as FlatInFeaturesOpenReach
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenRecovery as FlatInFeaturesOpenRecovery
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenRecoveryVariant as FlatInFeaturesOpenRecoveryVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenRestore as FlatInFeaturesOpenRestore
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenRun as FlatInFeaturesOpenRun
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenSecrets as FlatInFeaturesOpenSecrets
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenSecretsVariant as FlatInFeaturesOpenSecretsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenSetup as FlatInFeaturesOpenSetup
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenShells as FlatInFeaturesOpenShells
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenThread as FlatInFeaturesOpenThread
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenVariant as FlatInFeaturesOpenVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenVerify as FlatInFeaturesOpenVerify
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenVerifyVariant as FlatInFeaturesOpenVerifyVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenWorker as FlatInFeaturesOpenWorker
import io.cortexkit.alfonso.bridge.flat.InFeaturesPart as FlatInFeaturesPart
import io.cortexkit.alfonso.bridge.flat.InFeaturesPartVariant as FlatInFeaturesPartVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesPlaceToMake as FlatInFeaturesPlaceToMake
import io.cortexkit.alfonso.bridge.flat.InFeaturesPlaceToMakeVariant as FlatInFeaturesPlaceToMakeVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesReachAt as FlatInFeaturesReachAt
import io.cortexkit.alfonso.bridge.flat.InFeaturesReachAtVariant as FlatInFeaturesReachAtVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesRefusedMessage as FlatInFeaturesRefusedMessage
import io.cortexkit.alfonso.bridge.flat.InFeaturesSignInsAt as FlatInFeaturesSignInsAt
import io.cortexkit.alfonso.bridge.flat.InFeaturesSignInsAtVariant as FlatInFeaturesSignInsAtVariant
import io.cortexkit.alfonso.bridge.flat.PairOfComputerKeyAndInProgramsProgram as FlatPairOfComputerKeyAndInProgramsProgram
import io.cortexkit.alfonso.bridge.programs.Program as ProgramOfPrograms

/** Each function puts one value into the buffer and returns its place there. */
internal class FeaturesWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inFeaturesSignInsAt(from: SignInsAtOfFeatures): Int = when (from) {
        SignInsAtOfFeatures.List -> {
            FlatInFeaturesSignInsAt.startInFeaturesSignInsAt(to)
            FlatInFeaturesSignInsAt.addVariant(to, FlatInFeaturesSignInsAtVariant.List)
            FlatInFeaturesSignInsAt.endInFeaturesSignInsAt(to)
        }
        is SignInsAtOfFeatures.Computers -> {
            val place = all.signins.inSigninsPlace(from.place)
            FlatInFeaturesSignInsAt.startInFeaturesSignInsAt(to)
            FlatInFeaturesSignInsAt.addVariant(to, FlatInFeaturesSignInsAtVariant.Computers)
            FlatInFeaturesSignInsAt.addPlace(to, place)
            FlatInFeaturesSignInsAt.endInFeaturesSignInsAt(to)
        }
        is SignInsAtOfFeatures.One -> {
            val place = all.signins.inSigninsPlace(from.place)
            FlatInFeaturesSignInsAt.startInFeaturesSignInsAt(to)
            FlatInFeaturesSignInsAt.addVariant(to, FlatInFeaturesSignInsAtVariant.One)
            FlatInFeaturesSignInsAt.addPlace(to, place)
            FlatInFeaturesSignInsAt.endInFeaturesSignInsAt(to)
        }
        is SignInsAtOfFeatures.Access -> {
            val place = all.signins.inSigninsPlace(from.place)
            val grant = text(from.grant)
            FlatInFeaturesSignInsAt.startInFeaturesSignInsAt(to)
            FlatInFeaturesSignInsAt.addVariant(to, FlatInFeaturesSignInsAtVariant.Access)
            FlatInFeaturesSignInsAt.addPlace(to, place)
            FlatInFeaturesSignInsAt.addGrant(to, grant)
            FlatInFeaturesSignInsAt.endInFeaturesSignInsAt(to)
        }
        is SignInsAtOfFeatures.Credential -> {
            val computer = text(from.computer.text)
            val id = text(from.id)
            FlatInFeaturesSignInsAt.startInFeaturesSignInsAt(to)
            FlatInFeaturesSignInsAt.addVariant(to, FlatInFeaturesSignInsAtVariant.Credential)
            FlatInFeaturesSignInsAt.addComputer(to, computer)
            FlatInFeaturesSignInsAt.addId(to, id)
            FlatInFeaturesSignInsAt.endInFeaturesSignInsAt(to)
        }
        is SignInsAtOfFeatures.Provider -> {
            val provider = text(from.provider)
            val providerComputer = from.computer?.let { text(it.text) } ?: 0
            FlatInFeaturesSignInsAt.startInFeaturesSignInsAt(to)
            FlatInFeaturesSignInsAt.addVariant(to, FlatInFeaturesSignInsAtVariant.Provider)
            FlatInFeaturesSignInsAt.addProvider(to, provider)
            FlatInFeaturesSignInsAt.addProviderComputer(to, providerComputer)
            FlatInFeaturesSignInsAt.endInFeaturesSignInsAt(to)
        }
    }

    fun inFeaturesPart(from: PartOfFeatures): Int = when (from) {
        PartOfFeatures.End -> {
            FlatInFeaturesPart.startInFeaturesPart(to)
            FlatInFeaturesPart.addVariant(to, FlatInFeaturesPartVariant.End)
            FlatInFeaturesPart.endInFeaturesPart(to)
        }
        is PartOfFeatures.From -> {
            FlatInFeaturesPart.startInFeaturesPart(to)
            FlatInFeaturesPart.addVariant(to, FlatInFeaturesPartVariant.From)
            FlatInFeaturesPart.addNumber(to, from.number)
            FlatInFeaturesPart.endInFeaturesPart(to)
        }
        is PartOfFeatures.Before -> {
            FlatInFeaturesPart.startInFeaturesPart(to)
            FlatInFeaturesPart.addVariant(to, FlatInFeaturesPartVariant.Before)
            FlatInFeaturesPart.addNumber(to, from.number)
            FlatInFeaturesPart.endInFeaturesPart(to)
        }
    }

    fun inFeaturesReachAt(from: ReachAtOfFeatures): Int = when (from) {
        ReachAtOfFeatures.Services -> {
            FlatInFeaturesReachAt.startInFeaturesReachAt(to)
            FlatInFeaturesReachAt.addVariant(to, FlatInFeaturesReachAtVariant.Services)
            FlatInFeaturesReachAt.endInFeaturesReachAt(to)
        }
        is ReachAtOfFeatures.Service -> {
            val service = text(from.service)
            FlatInFeaturesReachAt.startInFeaturesReachAt(to)
            FlatInFeaturesReachAt.addVariant(to, FlatInFeaturesReachAtVariant.Service)
            FlatInFeaturesReachAt.addService(to, service)
            FlatInFeaturesReachAt.endInFeaturesReachAt(to)
        }
        is ReachAtOfFeatures.Group -> {
            val service = text(from.service)
            val group = text(from.group)
            FlatInFeaturesReachAt.startInFeaturesReachAt(to)
            FlatInFeaturesReachAt.addVariant(to, FlatInFeaturesReachAtVariant.Group)
            FlatInFeaturesReachAt.addService(to, service)
            FlatInFeaturesReachAt.addGroup(to, group)
            FlatInFeaturesReachAt.endInFeaturesReachAt(to)
        }
    }

    fun inFeaturesPlaceToMake(from: PlaceToMakeOfFeatures): Int = when (from) {
        PlaceToMakeOfFeatures.LikeTheFonso -> {
            FlatInFeaturesPlaceToMake.startInFeaturesPlaceToMake(to)
            FlatInFeaturesPlaceToMake.addVariant(to, FlatInFeaturesPlaceToMakeVariant.LikeTheFonso)
            FlatInFeaturesPlaceToMake.endInFeaturesPlaceToMake(to)
        }
        is PlaceToMakeOfFeatures.Project -> {
            val name = text(from.name)
            FlatInFeaturesPlaceToMake.startInFeaturesPlaceToMake(to)
            FlatInFeaturesPlaceToMake.addVariant(to, FlatInFeaturesPlaceToMakeVariant.Project)
            FlatInFeaturesPlaceToMake.addName(to, name)
            FlatInFeaturesPlaceToMake.endInFeaturesPlaceToMake(to)
        }
        is PlaceToMakeOfFeatures.Workspace -> {
            val name = text(from.name)
            FlatInFeaturesPlaceToMake.startInFeaturesPlaceToMake(to)
            FlatInFeaturesPlaceToMake.addVariant(to, FlatInFeaturesPlaceToMakeVariant.Workspace)
            FlatInFeaturesPlaceToMake.addName(to, name)
            FlatInFeaturesPlaceToMake.endInFeaturesPlaceToMake(to)
        }
    }

    fun inFeaturesConnectionsAt(from: ConnectionsAtOfFeatures): Int = when (from) {
        ConnectionsAtOfFeatures.List -> {
            FlatInFeaturesConnectionsAt.startInFeaturesConnectionsAt(to)
            FlatInFeaturesConnectionsAt.addVariant(to, FlatInFeaturesConnectionsAtVariant.List)
            FlatInFeaturesConnectionsAt.endInFeaturesConnectionsAt(to)
        }
        is ConnectionsAtOfFeatures.One -> {
            val openConnection = inFeaturesOpenConnection(from.openConnection)
            FlatInFeaturesConnectionsAt.startInFeaturesConnectionsAt(to)
            FlatInFeaturesConnectionsAt.addVariant(to, FlatInFeaturesConnectionsAtVariant.One)
            FlatInFeaturesConnectionsAt.addOpenConnection(to, openConnection)
            FlatInFeaturesConnectionsAt.endInFeaturesConnectionsAt(to)
        }
        is ConnectionsAtOfFeatures.Tools -> {
            val openConnection = inFeaturesOpenConnection(from.openConnection)
            FlatInFeaturesConnectionsAt.startInFeaturesConnectionsAt(to)
            FlatInFeaturesConnectionsAt.addVariant(to, FlatInFeaturesConnectionsAtVariant.Tools)
            FlatInFeaturesConnectionsAt.addOpenConnection(to, openConnection)
            FlatInFeaturesConnectionsAt.endInFeaturesConnectionsAt(to)
        }
        is ConnectionsAtOfFeatures.History -> {
            val openConnection = inFeaturesOpenConnection(from.openConnection)
            FlatInFeaturesConnectionsAt.startInFeaturesConnectionsAt(to)
            FlatInFeaturesConnectionsAt.addVariant(to, FlatInFeaturesConnectionsAtVariant.History)
            FlatInFeaturesConnectionsAt.addOpenConnection(to, openConnection)
            FlatInFeaturesConnectionsAt.endInFeaturesConnectionsAt(to)
        }
    }

    fun inFeaturesOpenConnection(from: OpenConnectionOfFeatures): Int {
        val key = all.connections.inConnectionsConnectionKey(from.key)
        val seen = from.seen?.let { bytes(it.bytes) } ?: 0
        FlatInFeaturesOpenConnection.startInFeaturesOpenConnection(to)
        FlatInFeaturesOpenConnection.addKey(to, key)
        FlatInFeaturesOpenConnection.addSeen(to, seen)
        return FlatInFeaturesOpenConnection.endInFeaturesOpenConnection(to)
    }

    fun inFeaturesOpenThread(from: OpenThreadOfFeatures): Int {
        val fonso = text(from.fonso.text)
        val other = text(from.other.text)
        val computer = text(from.computer.text)
        val message = from.message?.let { text(it) } ?: 0
        FlatInFeaturesOpenThread.startInFeaturesOpenThread(to)
        FlatInFeaturesOpenThread.addFonso(to, fonso)
        FlatInFeaturesOpenThread.addOther(to, other)
        FlatInFeaturesOpenThread.addComputer(to, computer)
        FlatInFeaturesOpenThread.addMessage(to, message)
        return FlatInFeaturesOpenThread.endInFeaturesOpenThread(to)
    }

    fun inFeaturesOpenWorker(from: OpenWorkerOfFeatures): Int {
        val fonso = text(from.fonso.text)
        val work = all.details.inDetailsWorkKey(from.work)
        FlatInFeaturesOpenWorker.startInFeaturesOpenWorker(to)
        FlatInFeaturesOpenWorker.addFonso(to, fonso)
        FlatInFeaturesOpenWorker.addWork(to, work)
        return FlatInFeaturesOpenWorker.endInFeaturesOpenWorker(to)
    }

    fun inFeaturesOpen(from: OpenOfFeatures): Int = when (from) {
        is OpenOfFeatures.Programs -> {
            val openPrograms = inFeaturesOpenPrograms(from.openPrograms)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Programs)
            FlatInFeaturesOpen.addOpenPrograms(to, openPrograms)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Run -> {
            val openRun = inFeaturesOpenRun(from.openRun)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Run)
            FlatInFeaturesOpen.addOpenRun(to, openRun)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        OpenOfFeatures.Budgets -> {
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Budgets)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.SignIns -> {
            val signInsAt = inFeaturesSignInsAt(from.signInsAt)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.SignIns)
            FlatInFeaturesOpen.addSignInsAt(to, signInsAt)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Secrets -> {
            val openSecrets = inFeaturesOpenSecrets(from.openSecrets)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Secrets)
            FlatInFeaturesOpen.addOpenSecrets(to, openSecrets)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Shells -> {
            val openShells = inFeaturesOpenShells(from.openShells)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Shells)
            FlatInFeaturesOpen.addOpenShells(to, openShells)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Verify -> {
            val openVerify = inFeaturesOpenVerify(from.openVerify)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Verify)
            FlatInFeaturesOpen.addOpenVerify(to, openVerify)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Folders -> {
            val computer = text(from.computer.text)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Folders)
            FlatInFeaturesOpen.addComputer(to, computer)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.History -> {
            val openHistory = inFeaturesOpenHistory(from.openHistory)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.History)
            FlatInFeaturesOpen.addOpenHistory(to, openHistory)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Profile -> {
            val openProfile = inFeaturesOpenProfile(from.openProfile)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Profile)
            FlatInFeaturesOpen.addOpenProfile(to, openProfile)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Reach -> {
            val openReach = inFeaturesOpenReach(from.openReach)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Reach)
            FlatInFeaturesOpen.addOpenReach(to, openReach)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Hiring -> {
            val openHiring = inFeaturesOpenHiring(from.openHiring)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Hiring)
            FlatInFeaturesOpen.addOpenHiring(to, openHiring)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Setup -> {
            val openSetup = inFeaturesOpenSetup(from.openSetup)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Setup)
            FlatInFeaturesOpen.addOpenSetup(to, openSetup)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Journey -> {
            val openJourney = inFeaturesOpenJourney(from.openJourney)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Journey)
            FlatInFeaturesOpen.addOpenJourney(to, openJourney)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Automations -> {
            val view = all.automations.inAutomationsView(from.view)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Automations)
            FlatInFeaturesOpen.addView(to, view)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Project -> {
            val openProject = inFeaturesOpenProject(from.openProject)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Project)
            FlatInFeaturesOpen.addOpenProject(to, openProject)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Makeup -> {
            val openMakeup = inFeaturesOpenMakeup(from.openMakeup)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Makeup)
            FlatInFeaturesOpen.addOpenMakeup(to, openMakeup)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.MakeupPreview -> {
            val openMakeupPreview = inFeaturesOpenMakeupPreview(from.openMakeupPreview)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.MakeupPreview)
            FlatInFeaturesOpen.addOpenMakeupPreview(to, openMakeupPreview)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Context -> {
            val openContext = inFeaturesOpenContext(from.openContext)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Context)
            FlatInFeaturesOpen.addOpenContext(to, openContext)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Notices -> {
            val openNotices = inFeaturesOpenNotices(from.openNotices)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Notices)
            FlatInFeaturesOpen.addOpenNotices(to, openNotices)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Quotas -> {
            val openQuotas = inFeaturesOpenQuotas(from.openQuotas)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Quotas)
            FlatInFeaturesOpen.addOpenQuotas(to, openQuotas)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Panel -> {
            val openPanel = inFeaturesOpenPanel(from.openPanel)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Panel)
            FlatInFeaturesOpen.addOpenPanel(to, openPanel)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Catalog -> {
            val openCatalog = inFeaturesOpenCatalog(from.openCatalog)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Catalog)
            FlatInFeaturesOpen.addOpenCatalog(to, openCatalog)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Connections -> {
            val connectionsAt = inFeaturesConnectionsAt(from.connectionsAt)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Connections)
            FlatInFeaturesOpen.addConnectionsAt(to, connectionsAt)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Recovery -> {
            val openRecovery = inFeaturesOpenRecovery(from.openRecovery)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Recovery)
            FlatInFeaturesOpen.addOpenRecovery(to, openRecovery)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Threads -> {
            val openThread = inFeaturesOpenThread(from.openThread)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Threads)
            FlatInFeaturesOpen.addOpenThread(to, openThread)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Artifacts -> {
            val openArtifacts = inFeaturesOpenArtifacts(from.openArtifacts)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Artifacts)
            FlatInFeaturesOpen.addOpenArtifacts(to, openArtifacts)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Members -> {
            val open = all.members.inMembersOpen(from.open)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Members)
            FlatInFeaturesOpen.addOpen(to, open)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Worker -> {
            val openWorker = inFeaturesOpenWorker(from.openWorker)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Worker)
            FlatInFeaturesOpen.addOpenWorker(to, openWorker)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Restore -> {
            val openRestore = inFeaturesOpenRestore(from.openRestore)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Restore)
            FlatInFeaturesOpen.addOpenRestore(to, openRestore)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.ComputerDevices -> {
            val openComputerDevices = inFeaturesOpenComputerDevices(from.openComputerDevices)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.ComputerDevices)
            FlatInFeaturesOpen.addOpenComputerDevices(to, openComputerDevices)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        is OpenOfFeatures.Mail -> {
            val openMail = inFeaturesOpenMail(from.openMail)
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.Mail)
            FlatInFeaturesOpen.addOpenMail(to, openMail)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
        OpenOfFeatures.AllComputers -> {
            FlatInFeaturesOpen.startInFeaturesOpen(to)
            FlatInFeaturesOpen.addVariant(to, FlatInFeaturesOpenVariant.AllComputers)
            FlatInFeaturesOpen.endInFeaturesOpen(to)
        }
    }

    fun inFeaturesOpenPrograms(from: OpenProgramsOfFeatures): Int {
        val refused = places(from.refused) { inFeaturesRefusedMessage(it) }
        val inSight = places(from.inSight) { all.programs.inProgramsShown(it) }
        val sheet = from.sheet?.let { pairOfComputerKeyAndInProgramsProgram(it) } ?: 0
        FlatInFeaturesOpenPrograms.startInFeaturesOpenPrograms(to)
        FlatInFeaturesOpenPrograms.addRefused(to, refused)
        FlatInFeaturesOpenPrograms.addInSight(to, inSight)
        FlatInFeaturesOpenPrograms.addSheet(to, sheet)
        return FlatInFeaturesOpenPrograms.endInFeaturesOpenPrograms(to)
    }

    fun inFeaturesRefusedMessage(from: RefusedMessageOfFeatures): Int {
        val card = text(from.card.text)
        val computer = text(from.computer.text)
        val program = from.program?.let { all.programs.inProgramsProgram(it) } ?: 0
        val harness = text(from.harness)
        FlatInFeaturesRefusedMessage.startInFeaturesRefusedMessage(to)
        FlatInFeaturesRefusedMessage.addCard(to, card)
        FlatInFeaturesRefusedMessage.addComputer(to, computer)
        FlatInFeaturesRefusedMessage.addProgram(to, program)
        FlatInFeaturesRefusedMessage.addHarness(to, harness)
        FlatInFeaturesRefusedMessage.addIsBroken(to, from.isBroken)
        return FlatInFeaturesRefusedMessage.endInFeaturesRefusedMessage(to)
    }

    fun inFeaturesOpenRun(from: OpenRunOfFeatures): Int {
        val computer = text(from.computer.text)
        val run = text(from.run)
        val fonso = from.fonso?.let { text(it.text) } ?: 0
        FlatInFeaturesOpenRun.startInFeaturesOpenRun(to)
        FlatInFeaturesOpenRun.addComputer(to, computer)
        FlatInFeaturesOpenRun.addRun(to, run)
        FlatInFeaturesOpenRun.addFonso(to, fonso)
        FlatInFeaturesOpenRun.addText(to, from.text)
        return FlatInFeaturesOpenRun.endInFeaturesOpenRun(to)
    }

    fun inFeaturesOpenSecrets(from: OpenSecretsOfFeatures): Int = when (from) {
        OpenSecretsOfFeatures.List -> {
            FlatInFeaturesOpenSecrets.startInFeaturesOpenSecrets(to)
            FlatInFeaturesOpenSecrets.addVariant(to, FlatInFeaturesOpenSecretsVariant.List)
            FlatInFeaturesOpenSecrets.endInFeaturesOpenSecrets(to)
        }
        is OpenSecretsOfFeatures.Service -> {
            val computer = text(from.computer.text)
            val provider = text(from.provider)
            val connection = text(from.connection)
            FlatInFeaturesOpenSecrets.startInFeaturesOpenSecrets(to)
            FlatInFeaturesOpenSecrets.addVariant(to, FlatInFeaturesOpenSecretsVariant.Service)
            FlatInFeaturesOpenSecrets.addComputer(to, computer)
            FlatInFeaturesOpenSecrets.addProvider(to, provider)
            FlatInFeaturesOpenSecrets.addConnection(to, connection)
            FlatInFeaturesOpenSecrets.endInFeaturesOpenSecrets(to)
        }
    }

    fun inFeaturesOpenShells(from: OpenShellsOfFeatures): Int {
        val fonso = text(from.fonso.text)
        FlatInFeaturesOpenShells.startInFeaturesOpenShells(to)
        FlatInFeaturesOpenShells.addFonso(to, fonso)
        return FlatInFeaturesOpenShells.endInFeaturesOpenShells(to)
    }

    fun inFeaturesOpenVerify(from: OpenVerifyOfFeatures): Int = when (from) {
        OpenVerifyOfFeatures.ByItself -> {
            FlatInFeaturesOpenVerify.startInFeaturesOpenVerify(to)
            FlatInFeaturesOpenVerify.addVariant(to, FlatInFeaturesOpenVerifyVariant.ByItself)
            FlatInFeaturesOpenVerify.endInFeaturesOpenVerify(to)
        }
        is OpenVerifyOfFeatures.Alert -> {
            val computer = text(from.computer.text)
            val reference = text(from.reference)
            FlatInFeaturesOpenVerify.startInFeaturesOpenVerify(to)
            FlatInFeaturesOpenVerify.addVariant(to, FlatInFeaturesOpenVerifyVariant.Alert)
            FlatInFeaturesOpenVerify.addComputer(to, computer)
            FlatInFeaturesOpenVerify.addReference(to, reference)
            FlatInFeaturesOpenVerify.addExpiresAtMs(to, from.expiresAtMs)
            FlatInFeaturesOpenVerify.endInFeaturesOpenVerify(to)
        }
    }

    fun inFeaturesOpenHistory(from: OpenHistoryOfFeatures): Int {
        val fonso = from.fonso?.let { text(it.text) } ?: 0
        FlatInFeaturesOpenHistory.startInFeaturesOpenHistory(to)
        FlatInFeaturesOpenHistory.addFonso(to, fonso)
        return FlatInFeaturesOpenHistory.endInFeaturesOpenHistory(to)
    }

    fun inFeaturesOpenProfile(from: OpenProfileOfFeatures): Int {
        FlatInFeaturesOpenProfile.startInFeaturesOpenProfile(to)
        FlatInFeaturesOpenProfile.addShowsKnown(to, from.showsKnown)
        return FlatInFeaturesOpenProfile.endInFeaturesOpenProfile(to)
    }

    fun inFeaturesOpenReach(from: OpenReachOfFeatures): Int {
        val computer = text(from.computer.text)
        val at = inFeaturesReachAt(from.at)
        FlatInFeaturesOpenReach.startInFeaturesOpenReach(to)
        FlatInFeaturesOpenReach.addComputer(to, computer)
        FlatInFeaturesOpenReach.addAt(to, at)
        return FlatInFeaturesOpenReach.endInFeaturesOpenReach(to)
    }

    fun inFeaturesOpenHiring(from: OpenHiringOfFeatures): Int = when (from) {
        is OpenHiringOfFeatures.New -> {
            val fonso = from.fonso?.let { text(it.text) } ?: 0
            FlatInFeaturesOpenHiring.startInFeaturesOpenHiring(to)
            FlatInFeaturesOpenHiring.addVariant(to, FlatInFeaturesOpenHiringVariant.New)
            FlatInFeaturesOpenHiring.addFonso(to, fonso)
            FlatInFeaturesOpenHiring.endInFeaturesOpenHiring(to)
        }
        is OpenHiringOfFeatures.ChangeFirst -> {
            val computer = text(from.computer.text)
            val question = text(from.question.text)
            FlatInFeaturesOpenHiring.startInFeaturesOpenHiring(to)
            FlatInFeaturesOpenHiring.addVariant(to, FlatInFeaturesOpenHiringVariant.ChangeFirst)
            FlatInFeaturesOpenHiring.addComputer(to, computer)
            FlatInFeaturesOpenHiring.addQuestion(to, question)
            FlatInFeaturesOpenHiring.endInFeaturesOpenHiring(to)
        }
        is OpenHiringOfFeatures.Again -> {
            val saved = bytes(from.saved.bytes)
            FlatInFeaturesOpenHiring.startInFeaturesOpenHiring(to)
            FlatInFeaturesOpenHiring.addVariant(to, FlatInFeaturesOpenHiringVariant.Again)
            FlatInFeaturesOpenHiring.addSaved(to, saved)
            FlatInFeaturesOpenHiring.endInFeaturesOpenHiring(to)
        }
    }

    fun inFeaturesOpenSetup(from: OpenSetupOfFeatures): Int {
        val fonso = text(from.fonso.text)
        val zone = all.setup.inSetupZone(from.zone)
        FlatInFeaturesOpenSetup.startInFeaturesOpenSetup(to)
        FlatInFeaturesOpenSetup.addFonso(to, fonso)
        FlatInFeaturesOpenSetup.addPlace(to, from.place.ordinal)
        FlatInFeaturesOpenSetup.addZone(to, zone)
        return FlatInFeaturesOpenSetup.endInFeaturesOpenSetup(to)
    }

    fun inFeaturesOpenJourney(from: OpenJourneyOfFeatures): Int {
        val fonso = text(from.fonso.text)
        FlatInFeaturesOpenJourney.startInFeaturesOpenJourney(to)
        FlatInFeaturesOpenJourney.addFonso(to, fonso)
        return FlatInFeaturesOpenJourney.endInFeaturesOpenJourney(to)
    }

    fun inFeaturesOpenProject(from: OpenProjectOfFeatures): Int {
        val computer = text(from.computer.text)
        val project = text(from.project)
        FlatInFeaturesOpenProject.startInFeaturesOpenProject(to)
        FlatInFeaturesOpenProject.addComputer(to, computer)
        FlatInFeaturesOpenProject.addProject(to, project)
        return FlatInFeaturesOpenProject.endInFeaturesOpenProject(to)
    }

    fun inFeaturesOpenMakeup(from: OpenMakeupOfFeatures): Int {
        val fonso = text(from.fonso.text)
        val draft = from.draft?.let { bytes(it) } ?: 0
        FlatInFeaturesOpenMakeup.startInFeaturesOpenMakeup(to)
        FlatInFeaturesOpenMakeup.addFonso(to, fonso)
        from.tab?.let { present { FlatInFeaturesOpenMakeup.addTab(to, it.ordinal) } }
        FlatInFeaturesOpenMakeup.addDraft(to, draft)
        return FlatInFeaturesOpenMakeup.endInFeaturesOpenMakeup(to)
    }

    fun inFeaturesOpenMakeupPreview(from: OpenMakeupPreviewOfFeatures): Int {
        val computer = text(from.computer.text)
        val persona = all.hiring.inHiringPersonaPreview(from.persona)
        FlatInFeaturesOpenMakeupPreview.startInFeaturesOpenMakeupPreview(to)
        FlatInFeaturesOpenMakeupPreview.addComputer(to, computer)
        FlatInFeaturesOpenMakeupPreview.addPersona(to, persona)
        FlatInFeaturesOpenMakeupPreview.addTab(to, from.tab.ordinal)
        return FlatInFeaturesOpenMakeupPreview.endInFeaturesOpenMakeupPreview(to)
    }

    fun inFeaturesOpenContext(from: OpenContextOfFeatures): Int {
        val fonso = text(from.fonso.text)
        FlatInFeaturesOpenContext.startInFeaturesOpenContext(to)
        FlatInFeaturesOpenContext.addFonso(to, fonso)
        FlatInFeaturesOpenContext.addView(to, from.view.ordinal)
        return FlatInFeaturesOpenContext.endInFeaturesOpenContext(to)
    }

    fun inFeaturesOpenNotices(from: OpenNoticesOfFeatures): Int = when (from) {
        OpenNoticesOfFeatures.List -> {
            FlatInFeaturesOpenNotices.startInFeaturesOpenNotices(to)
            FlatInFeaturesOpenNotices.addVariant(to, FlatInFeaturesOpenNoticesVariant.List)
            FlatInFeaturesOpenNotices.endInFeaturesOpenNotices(to)
        }
        is OpenNoticesOfFeatures.One -> {
            val notice = all.notices.inNoticesNoticeKey(from.notice)
            FlatInFeaturesOpenNotices.startInFeaturesOpenNotices(to)
            FlatInFeaturesOpenNotices.addVariant(to, FlatInFeaturesOpenNoticesVariant.One)
            FlatInFeaturesOpenNotices.addNotice(to, notice)
            FlatInFeaturesOpenNotices.endInFeaturesOpenNotices(to)
        }
    }

    fun inFeaturesOpenQuotas(from: OpenQuotasOfFeatures): Int {
        val account = from.account?.let { all.quotas.inQuotasAccountKey(it) } ?: 0
        FlatInFeaturesOpenQuotas.startInFeaturesOpenQuotas(to)
        FlatInFeaturesOpenQuotas.addAccount(to, account)
        return FlatInFeaturesOpenQuotas.endInFeaturesOpenQuotas(to)
    }

    fun inFeaturesOpenPanel(from: OpenPanelOfFeatures): Int {
        val fonso = text(from.fonso.text)
        FlatInFeaturesOpenPanel.startInFeaturesOpenPanel(to)
        FlatInFeaturesOpenPanel.addFonso(to, fonso)
        return FlatInFeaturesOpenPanel.endInFeaturesOpenPanel(to)
    }

    fun inFeaturesOpenCatalog(from: OpenCatalogOfFeatures): Int {
        val view = all.catalog.inCatalogView(from.view)
        val packageIt = from.`package`?.let { all.catalog.inCatalogPackageId(it) } ?: 0
        val sheet = from.sheet?.let { all.install.inInstallAsked(it) } ?: 0
        FlatInFeaturesOpenCatalog.startInFeaturesOpenCatalog(to)
        FlatInFeaturesOpenCatalog.addView(to, view)
        FlatInFeaturesOpenCatalog.addPackageIt(to, packageIt)
        FlatInFeaturesOpenCatalog.addSheet(to, sheet)
        return FlatInFeaturesOpenCatalog.endInFeaturesOpenCatalog(to)
    }

    fun inFeaturesOpenRecovery(from: OpenRecoveryOfFeatures): Int = when (from) {
        is OpenRecoveryOfFeatures.Card -> {
            val computer = text(from.computer.text)
            val card = text(from.card)
            FlatInFeaturesOpenRecovery.startInFeaturesOpenRecovery(to)
            FlatInFeaturesOpenRecovery.addVariant(to, FlatInFeaturesOpenRecoveryVariant.Card)
            FlatInFeaturesOpenRecovery.addComputer(to, computer)
            FlatInFeaturesOpenRecovery.addCard(to, card)
            FlatInFeaturesOpenRecovery.endInFeaturesOpenRecovery(to)
        }
        OpenRecoveryOfFeatures.File -> {
            FlatInFeaturesOpenRecovery.startInFeaturesOpenRecovery(to)
            FlatInFeaturesOpenRecovery.addVariant(to, FlatInFeaturesOpenRecoveryVariant.File)
            FlatInFeaturesOpenRecovery.endInFeaturesOpenRecovery(to)
        }
    }

    fun inFeaturesOpenArtifacts(from: OpenArtifactsOfFeatures): Int {
        val fonso = text(from.fonso.text)
        FlatInFeaturesOpenArtifacts.startInFeaturesOpenArtifacts(to)
        FlatInFeaturesOpenArtifacts.addFonso(to, fonso)
        FlatInFeaturesOpenArtifacts.addIsInFront(to, from.isInFront)
        return FlatInFeaturesOpenArtifacts.endInFeaturesOpenArtifacts(to)
    }

    fun inFeaturesOpenRestore(from: OpenRestoreOfFeatures): Int {
        val computer = text(from.computer.text)
        FlatInFeaturesOpenRestore.startInFeaturesOpenRestore(to)
        FlatInFeaturesOpenRestore.addComputer(to, computer)
        return FlatInFeaturesOpenRestore.endInFeaturesOpenRestore(to)
    }

    fun inFeaturesOpenComputerDevices(from: OpenComputerDevicesOfFeatures): Int {
        val computer = text(from.computer.text)
        FlatInFeaturesOpenComputerDevices.startInFeaturesOpenComputerDevices(to)
        FlatInFeaturesOpenComputerDevices.addComputer(to, computer)
        return FlatInFeaturesOpenComputerDevices.endInFeaturesOpenComputerDevices(to)
    }

    fun inFeaturesOpenMail(from: OpenMailOfFeatures): Int {
        val fonso = text(from.fonso.text)
        FlatInFeaturesOpenMail.startInFeaturesOpenMail(to)
        FlatInFeaturesOpenMail.addFonso(to, fonso)
        FlatInFeaturesOpenMail.addPlace(to, from.place.ordinal)
        return FlatInFeaturesOpenMail.endInFeaturesOpenMail(to)
    }

    fun inFeaturesInput(from: InputOfFeatures): Int = when (from) {
        is InputOfFeatures.Programs -> {
            val onPrograms = inFeaturesOnPrograms(from.onPrograms)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Programs)
            FlatInFeaturesInput.addOnPrograms(to, onPrograms)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Run -> {
            val onRun = inFeaturesOnRun(from.onRun)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Run)
            FlatInFeaturesInput.addOnRun(to, onRun)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Budgets -> {
            val onBudgets = inFeaturesOnBudgets(from.onBudgets)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Budgets)
            FlatInFeaturesInput.addOnBudgets(to, onBudgets)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.SignIns -> {
            val onSignIns = inFeaturesOnSignIns(from.onSignIns)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.SignIns)
            FlatInFeaturesInput.addOnSignIns(to, onSignIns)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Secrets -> {
            val onSecrets = inFeaturesOnSecrets(from.onSecrets)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Secrets)
            FlatInFeaturesInput.addOnSecrets(to, onSecrets)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Shells -> {
            val onShells = inFeaturesOnShells(from.onShells)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Shells)
            FlatInFeaturesInput.addOnShells(to, onShells)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Verify -> {
            val onVerify = inFeaturesOnVerify(from.onVerify)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Verify)
            FlatInFeaturesInput.addOnVerify(to, onVerify)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Folders -> {
            val onFolders = inFeaturesOnFolders(from.onFolders)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Folders)
            FlatInFeaturesInput.addOnFolders(to, onFolders)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.History -> {
            val onHistory = inFeaturesOnHistory(from.onHistory)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.History)
            FlatInFeaturesInput.addOnHistory(to, onHistory)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Profile -> {
            val onProfile = inFeaturesOnProfile(from.onProfile)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Profile)
            FlatInFeaturesInput.addOnProfile(to, onProfile)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Reach -> {
            val onReach = inFeaturesOnReach(from.onReach)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Reach)
            FlatInFeaturesInput.addOnReach(to, onReach)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Hiring -> {
            val onHiring = inFeaturesOnHiring(from.onHiring)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Hiring)
            FlatInFeaturesInput.addOnHiring(to, onHiring)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Setup -> {
            val onSetup = inFeaturesOnSetup(from.onSetup)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Setup)
            FlatInFeaturesInput.addOnSetup(to, onSetup)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Journey -> {
            val onJourney = inFeaturesOnJourney(from.onJourney)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Journey)
            FlatInFeaturesInput.addOnJourney(to, onJourney)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Automations -> {
            val onAutomations = inFeaturesOnAutomations(from.onAutomations)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Automations)
            FlatInFeaturesInput.addOnAutomations(to, onAutomations)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Project -> {
            val onProject = inFeaturesOnProject(from.onProject)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Project)
            FlatInFeaturesInput.addOnProject(to, onProject)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Makeup -> {
            val onMakeup = inFeaturesOnMakeup(from.onMakeup)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Makeup)
            FlatInFeaturesInput.addOnMakeup(to, onMakeup)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.MakeupPreview -> {
            val onMakeupPreview = inFeaturesOnMakeupPreview(from.onMakeupPreview)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.MakeupPreview)
            FlatInFeaturesInput.addOnMakeupPreview(to, onMakeupPreview)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Context -> {
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Context)
            FlatInFeaturesInput.addOnContext(to, from.onContext.ordinal)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Notices -> {
            val does = all.notices.inNoticesDoes(from.does)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Notices)
            FlatInFeaturesInput.addDoes(to, does)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Quotas -> {
            val onQuotas = inFeaturesOnQuotas(from.onQuotas)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Quotas)
            FlatInFeaturesInput.addOnQuotas(to, onQuotas)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Panel -> {
            val onPanel = all.panel.inPanelOnPanel(from.onPanel)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Panel)
            FlatInFeaturesInput.addOnPanel(to, onPanel)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Catalog -> {
            val onCatalog = inFeaturesOnCatalog(from.onCatalog)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Catalog)
            FlatInFeaturesInput.addOnCatalog(to, onCatalog)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Connections -> {
            val onConnections = inFeaturesOnConnections(from.onConnections)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Connections)
            FlatInFeaturesInput.addOnConnections(to, onConnections)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Recovery -> {
            val onRecovery = inFeaturesOnRecovery(from.onRecovery)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Recovery)
            FlatInFeaturesInput.addOnRecovery(to, onRecovery)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Threads -> {
            val onThread = all.threads.inThreadsOnThread(from.onThread)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Threads)
            FlatInFeaturesInput.addOnThread(to, onThread)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Artifacts -> {
            val onArtifacts = inFeaturesOnArtifacts(from.onArtifacts)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Artifacts)
            FlatInFeaturesInput.addOnArtifacts(to, onArtifacts)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Members -> {
            val did = all.members.inMembersDid(from.did)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Members)
            FlatInFeaturesInput.addDid(to, did)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Worker -> {
            val onWorker = inFeaturesOnWorker(from.onWorker)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Worker)
            FlatInFeaturesInput.addOnWorker(to, onWorker)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Restore -> {
            val onRestore = inFeaturesOnRestore(from.onRestore)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Restore)
            FlatInFeaturesInput.addOnRestore(to, onRestore)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.ComputerDevices -> {
            val onComputerDevices = inFeaturesOnComputerDevices(from.onComputerDevices)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.ComputerDevices)
            FlatInFeaturesInput.addOnComputerDevices(to, onComputerDevices)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.Mail -> {
            val onMail = all.mail.inMailOnMail(from.onMail)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.Mail)
            FlatInFeaturesInput.addOnMail(to, onMail)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
        is InputOfFeatures.AllComputers -> {
            val onAllComputers = inFeaturesOnAllComputers(from.onAllComputers)
            FlatInFeaturesInput.startInFeaturesInput(to)
            FlatInFeaturesInput.addVariant(to, FlatInFeaturesInputVariant.AllComputers)
            FlatInFeaturesInput.addOnAllComputers(to, onAllComputers)
            FlatInFeaturesInput.endInFeaturesInput(to)
        }
    }

    fun inFeaturesOnPrograms(from: OnProgramsOfFeatures): Int = when (from) {
        is OnProgramsOfFeatures.Refused -> {
            val refusedMessage = inFeaturesRefusedMessage(from.refusedMessage)
            FlatInFeaturesOnPrograms.startInFeaturesOnPrograms(to)
            FlatInFeaturesOnPrograms.addVariant(to, FlatInFeaturesOnProgramsVariant.Refused)
            FlatInFeaturesOnPrograms.addRefusedMessage(to, refusedMessage)
            FlatInFeaturesOnPrograms.endInFeaturesOnPrograms(to)
        }
        is OnProgramsOfFeatures.CardGone -> {
            val card = text(from.card.text)
            FlatInFeaturesOnPrograms.startInFeaturesOnPrograms(to)
            FlatInFeaturesOnPrograms.addVariant(to, FlatInFeaturesOnProgramsVariant.CardGone)
            FlatInFeaturesOnPrograms.addCard(to, card)
            FlatInFeaturesOnPrograms.endInFeaturesOnPrograms(to)
        }
        is OnProgramsOfFeatures.InSight -> {
            val list = places(from.list) { all.programs.inProgramsShown(it) }
            FlatInFeaturesOnPrograms.startInFeaturesOnPrograms(to)
            FlatInFeaturesOnPrograms.addVariant(to, FlatInFeaturesOnProgramsVariant.InSight)
            FlatInFeaturesOnPrograms.addList(to, list)
            FlatInFeaturesOnPrograms.endInFeaturesOnPrograms(to)
        }
        OnProgramsOfFeatures.LookAgain -> {
            FlatInFeaturesOnPrograms.startInFeaturesOnPrograms(to)
            FlatInFeaturesOnPrograms.addVariant(to, FlatInFeaturesOnProgramsVariant.LookAgain)
            FlatInFeaturesOnPrograms.endInFeaturesOnPrograms(to)
        }
        is OnProgramsOfFeatures.OpenSheet -> {
            val computer = text(from.computer.text)
            val program = all.programs.inProgramsProgram(from.program)
            FlatInFeaturesOnPrograms.startInFeaturesOnPrograms(to)
            FlatInFeaturesOnPrograms.addVariant(to, FlatInFeaturesOnProgramsVariant.OpenSheet)
            FlatInFeaturesOnPrograms.addComputer(to, computer)
            FlatInFeaturesOnPrograms.addProgram(to, program)
            FlatInFeaturesOnPrograms.endInFeaturesOnPrograms(to)
        }
        is OnProgramsOfFeatures.Press -> {
            FlatInFeaturesOnPrograms.startInFeaturesOnPrograms(to)
            FlatInFeaturesOnPrograms.addVariant(to, FlatInFeaturesOnProgramsVariant.Press)
            FlatInFeaturesOnPrograms.addPage(to, from.page.number)
            FlatInFeaturesOnPrograms.addButton(to, from.button.ordinal)
            FlatInFeaturesOnPrograms.endInFeaturesOnPrograms(to)
        }
    }

    fun inFeaturesOnRun(from: OnRunOfFeatures): Int = when (from) {
        is OnRunOfFeatures.Finger -> {
            FlatInFeaturesOnRun.startInFeaturesOnRun(to)
            FlatInFeaturesOnRun.addVariant(to, FlatInFeaturesOnRunVariant.Finger)
            FlatInFeaturesOnRun.addOn(to, from.on)
            FlatInFeaturesOnRun.endInFeaturesOnRun(to)
        }
        is OnRunOfFeatures.TextSize -> {
            FlatInFeaturesOnRun.startInFeaturesOnRun(to)
            FlatInFeaturesOnRun.addVariant(to, FlatInFeaturesOnRunVariant.TextSize)
            FlatInFeaturesOnRun.addPercent(to, from.percent)
            FlatInFeaturesOnRun.endInFeaturesOnRun(to)
        }
    }

    fun inFeaturesOnBudgets(from: OnBudgetsOfFeatures): Int = when (from) {
        OnBudgetsOfFeatures.Read -> {
            FlatInFeaturesOnBudgets.startInFeaturesOnBudgets(to)
            FlatInFeaturesOnBudgets.addVariant(to, FlatInFeaturesOnBudgetsVariant.Read)
            FlatInFeaturesOnBudgets.endInFeaturesOnBudgets(to)
        }
        is OnBudgetsOfFeatures.Unfold -> {
            FlatInFeaturesOnBudgets.startInFeaturesOnBudgets(to)
            FlatInFeaturesOnBudgets.addVariant(to, FlatInFeaturesOnBudgetsVariant.Unfold)
            FlatInFeaturesOnBudgets.addShortList(to, from.shortList.ordinal)
            FlatInFeaturesOnBudgets.addOn(to, from.on)
            FlatInFeaturesOnBudgets.endInFeaturesOnBudgets(to)
        }
        is OnBudgetsOfFeatures.CheckFonso -> {
            val fonso = from.fonso?.let { text(it.text) } ?: 0
            FlatInFeaturesOnBudgets.startInFeaturesOnBudgets(to)
            FlatInFeaturesOnBudgets.addVariant(to, FlatInFeaturesOnBudgetsVariant.CheckFonso)
            FlatInFeaturesOnBudgets.addFonso(to, fonso)
            FlatInFeaturesOnBudgets.endInFeaturesOnBudgets(to)
        }
        is OnBudgetsOfFeatures.CheckProject -> {
            val project = from.project?.let { text(it) } ?: 0
            FlatInFeaturesOnBudgets.startInFeaturesOnBudgets(to)
            FlatInFeaturesOnBudgets.addVariant(to, FlatInFeaturesOnBudgetsVariant.CheckProject)
            FlatInFeaturesOnBudgets.addProject(to, project)
            FlatInFeaturesOnBudgets.endInFeaturesOnBudgets(to)
        }
        is OnBudgetsOfFeatures.OpenApproval -> {
            val computer = text(from.computer.text)
            val approval = text(from.approval)
            FlatInFeaturesOnBudgets.startInFeaturesOnBudgets(to)
            FlatInFeaturesOnBudgets.addVariant(to, FlatInFeaturesOnBudgetsVariant.OpenApproval)
            FlatInFeaturesOnBudgets.addComputer(to, computer)
            FlatInFeaturesOnBudgets.addApproval(to, approval)
            FlatInFeaturesOnBudgets.endInFeaturesOnBudgets(to)
        }
        is OnBudgetsOfFeatures.OpenSignIn -> {
            val computer = text(from.computer.text)
            val id = text(from.id)
            FlatInFeaturesOnBudgets.startInFeaturesOnBudgets(to)
            FlatInFeaturesOnBudgets.addVariant(to, FlatInFeaturesOnBudgetsVariant.OpenSignIn)
            FlatInFeaturesOnBudgets.addComputer(to, computer)
            FlatInFeaturesOnBudgets.addId(to, id)
            FlatInFeaturesOnBudgets.endInFeaturesOnBudgets(to)
        }
    }

    fun inFeaturesOnSignIns(from: OnSignInsOfFeatures): Int = when (from) {
        OnSignInsOfFeatures.Read -> {
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.Read)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.RetryVault -> {
            val computer = text(from.computer.text)
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.RetryVault)
            FlatInFeaturesOnSignIns.addComputer(to, computer)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.Search -> {
            val text = text(from.text)
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.Search)
            FlatInFeaturesOnSignIns.addText(to, text)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.Goes -> {
            val signInsAt = inFeaturesSignInsAt(from.signInsAt)
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.Goes)
            FlatInFeaturesOnSignIns.addSignInsAt(to, signInsAt)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.Does -> {
            val seen = all.signins.inSigninsSeen(from.seen)
            val action = all.signins.inSigninsAction(from.action)
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.Does)
            FlatInFeaturesOnSignIns.addSeen(to, seen)
            FlatInFeaturesOnSignIns.addAction(to, action)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.OpenPlans -> {
            val seen = all.signins.inSigninsSeen(from.seen)
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.OpenPlans)
            FlatInFeaturesOnSignIns.addSeen(to, seen)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.OpenCost -> {
            val seen = all.signins.inSigninsSeen(from.seen)
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.OpenCost)
            FlatInFeaturesOnSignIns.addSeen(to, seen)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.OpenVersions -> {
            val seen = all.signins.inSigninsSeen(from.seen)
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.OpenVersions)
            FlatInFeaturesOnSignIns.addSeen(to, seen)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        OnSignInsOfFeatures.CloseSheet -> {
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.CloseSheet)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.ChoosePlan -> {
            val plan = from.plan?.let { text(it) } ?: 0
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.ChoosePlan)
            FlatInFeaturesOnSignIns.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSignIns.addPlan(to, plan)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.ChooseCost -> {
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.ChooseCost)
            FlatInFeaturesOnSignIns.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSignIns.addCost(to, from.cost.ordinal)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.ChooseVersion -> {
            val version = text(from.version)
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.ChooseVersion)
            FlatInFeaturesOnSignIns.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSignIns.addVersion(to, version)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
        is OnSignInsOfFeatures.OpenService -> {
            val key = all.connections.inConnectionsConnectionKey(from.key)
            val openServiceSeen = bytes(from.seen.bytes)
            FlatInFeaturesOnSignIns.startInFeaturesOnSignIns(to)
            FlatInFeaturesOnSignIns.addVariant(to, FlatInFeaturesOnSignInsVariant.OpenService)
            FlatInFeaturesOnSignIns.addKey(to, key)
            FlatInFeaturesOnSignIns.addOpenServiceSeen(to, openServiceSeen)
            FlatInFeaturesOnSignIns.endInFeaturesOnSignIns(to)
        }
    }

    fun inFeaturesOnSecrets(from: OnSecretsOfFeatures): Int = when (from) {
        OnSecretsOfFeatures.Read -> {
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Read)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.RetryVault -> {
            val computer = text(from.computer.text)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.RetryVault)
            FlatInFeaturesOnSecrets.addComputer(to, computer)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Search -> {
            val text = text(from.text)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Search)
            FlatInFeaturesOnSecrets.addText(to, text)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.PutAway -> {
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.PutAway)
            FlatInFeaturesOnSecrets.addNumber(to, from.number)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Revoke -> {
            val row = all.secrets.inSecretsRowKey(from.row)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Revoke)
            FlatInFeaturesOnSecrets.addRow(to, row)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.RevokeReported -> {
            val report = all.secrets.inSecretsReportKey(from.report)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.RevokeReported)
            FlatInFeaturesOnSecrets.addReport(to, report)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Delete -> {
            val card = all.secrets.inSecretsCardKey(from.card)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Delete)
            FlatInFeaturesOnSecrets.addCard(to, card)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.DeleteElsewhere -> {
            val key = all.secrets.inSecretsElsewhereKey(from.key)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.DeleteElsewhere)
            FlatInFeaturesOnSecrets.addKey(to, key)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Keep -> {
            val card = all.secrets.inSecretsCardKey(from.card)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Keep)
            FlatInFeaturesOnSecrets.addCard(to, card)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.KeepOn -> {
            val card = all.secrets.inSecretsCardKey(from.card)
            val computer = text(from.computer.text)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.KeepOn)
            FlatInFeaturesOnSecrets.addCard(to, card)
            FlatInFeaturesOnSecrets.addComputer(to, computer)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Pick -> {
            val computer = text(from.computer.text)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Pick)
            FlatInFeaturesOnSecrets.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSecrets.addComputer(to, computer)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.KeepPicked -> {
            val computer = text(from.computer.text)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.KeepPicked)
            FlatInFeaturesOnSecrets.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSecrets.addComputer(to, computer)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Share -> {
            val card = all.secrets.inSecretsCardKey(from.card)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Share)
            FlatInFeaturesOnSecrets.addCard(to, card)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Edit -> {
            val card = all.secrets.inSecretsCardKey(from.card)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Edit)
            FlatInFeaturesOnSecrets.addCard(to, card)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.OnEdit -> {
            val seenEdit = all.secrets.inSecretsSeenEdit(from.seenEdit)
            val onEdit = all.secrets.inSecretsOnEdit(from.onEdit)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.OnEdit)
            FlatInFeaturesOnSecrets.addSeenEdit(to, seenEdit)
            FlatInFeaturesOnSecrets.addOnEdit(to, onEdit)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        OnSecretsOfFeatures.Add -> {
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Add)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Confirm -> {
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Confirm)
            FlatInFeaturesOnSecrets.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Dismiss -> {
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Dismiss)
            FlatInFeaturesOnSecrets.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Edits -> {
            val edit = all.secrets.inSecretsEdit(from.edit)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Edits)
            FlatInFeaturesOnSecrets.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSecrets.addEdit(to, edit)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Types -> {
            val field = all.secrets.inSecretsField(from.field)
            val typed = bytes(from.typed.bytes)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Types)
            FlatInFeaturesOnSecrets.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSecrets.addField(to, field)
            FlatInFeaturesOnSecrets.addTyped(to, typed)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.Save -> {
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.Save)
            FlatInFeaturesOnSecrets.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.TryAgain -> {
            val saving = text(from.saving.text)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.TryAgain)
            FlatInFeaturesOnSecrets.addSaving(to, saving)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.StartOver -> {
            val saving = text(from.saving.text)
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.StartOver)
            FlatInFeaturesOnSecrets.addSaving(to, saving)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.AskAgain -> {
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.AskAgain)
            FlatInFeaturesOnSecrets.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
        is OnSecretsOfFeatures.GetKey -> {
            FlatInFeaturesOnSecrets.startInFeaturesOnSecrets(to)
            FlatInFeaturesOnSecrets.addVariant(to, FlatInFeaturesOnSecretsVariant.GetKey)
            FlatInFeaturesOnSecrets.addSheet(to, from.sheet.number)
            FlatInFeaturesOnSecrets.endInFeaturesOnSecrets(to)
        }
    }

    fun inFeaturesOnShells(from: OnShellsOfFeatures): Int = when (from) {
        is OnShellsOfFeatures.InFront -> {
            FlatInFeaturesOnShells.startInFeaturesOnShells(to)
            FlatInFeaturesOnShells.addVariant(to, FlatInFeaturesOnShellsVariant.InFront)
            FlatInFeaturesOnShells.addOn(to, from.on)
            FlatInFeaturesOnShells.endInFeaturesOnShells(to)
        }
        is OnShellsOfFeatures.Choose -> {
            FlatInFeaturesOnShells.startInFeaturesOnShells(to)
            FlatInFeaturesOnShells.addVariant(to, FlatInFeaturesOnShellsVariant.Choose)
            FlatInFeaturesOnShells.addChoice(to, from.choice.ordinal)
            FlatInFeaturesOnShells.endInFeaturesOnShells(to)
        }
        is OnShellsOfFeatures.Open -> {
            val command = text(from.command)
            FlatInFeaturesOnShells.startInFeaturesOnShells(to)
            FlatInFeaturesOnShells.addVariant(to, FlatInFeaturesOnShellsVariant.Open)
            FlatInFeaturesOnShells.addCommand(to, command)
            FlatInFeaturesOnShells.endInFeaturesOnShells(to)
        }
        OnShellsOfFeatures.Close -> {
            FlatInFeaturesOnShells.startInFeaturesOnShells(to)
            FlatInFeaturesOnShells.addVariant(to, FlatInFeaturesOnShellsVariant.Close)
            FlatInFeaturesOnShells.endInFeaturesOnShells(to)
        }
        OnShellsOfFeatures.Stop -> {
            FlatInFeaturesOnShells.startInFeaturesOnShells(to)
            FlatInFeaturesOnShells.addVariant(to, FlatInFeaturesOnShellsVariant.Stop)
            FlatInFeaturesOnShells.endInFeaturesOnShells(to)
        }
        is OnShellsOfFeatures.LookAt -> {
            val part = inFeaturesPart(from.part)
            FlatInFeaturesOnShells.startInFeaturesOnShells(to)
            FlatInFeaturesOnShells.addVariant(to, FlatInFeaturesOnShellsVariant.LookAt)
            FlatInFeaturesOnShells.addPart(to, part)
            FlatInFeaturesOnShells.endInFeaturesOnShells(to)
        }
        OnShellsOfFeatures.Copy -> {
            FlatInFeaturesOnShells.startInFeaturesOnShells(to)
            FlatInFeaturesOnShells.addVariant(to, FlatInFeaturesOnShellsVariant.Copy)
            FlatInFeaturesOnShells.endInFeaturesOnShells(to)
        }
        OnShellsOfFeatures.Share -> {
            FlatInFeaturesOnShells.startInFeaturesOnShells(to)
            FlatInFeaturesOnShells.addVariant(to, FlatInFeaturesOnShellsVariant.Share)
            FlatInFeaturesOnShells.endInFeaturesOnShells(to)
        }
    }

    fun inFeaturesOnVerify(from: OnVerifyOfFeatures): Int = when (from) {
        is OnVerifyOfFeatures.Touch -> {
            FlatInFeaturesOnVerify.startInFeaturesOnVerify(to)
            FlatInFeaturesOnVerify.addVariant(to, FlatInFeaturesOnVerifyVariant.Touch)
            FlatInFeaturesOnVerify.addSheet(to, from.sheet.number)
            FlatInFeaturesOnVerify.addTouch(to, from.touch.ordinal)
            FlatInFeaturesOnVerify.endInFeaturesOnVerify(to)
        }
        is OnVerifyOfFeatures.WasRead -> {
            FlatInFeaturesOnVerify.startInFeaturesOnVerify(to)
            FlatInFeaturesOnVerify.addVariant(to, FlatInFeaturesOnVerifyVariant.WasRead)
            FlatInFeaturesOnVerify.addSheet(to, from.sheet.number)
            FlatInFeaturesOnVerify.endInFeaturesOnVerify(to)
        }
    }

    fun inFeaturesOnFolders(from: OnFoldersOfFeatures): Int = when (from) {
        OnFoldersOfFeatures.Look -> {
            FlatInFeaturesOnFolders.startInFeaturesOnFolders(to)
            FlatInFeaturesOnFolders.addVariant(to, FlatInFeaturesOnFoldersVariant.Look)
            FlatInFeaturesOnFolders.endInFeaturesOnFolders(to)
        }
        is OnFoldersOfFeatures.Press -> {
            val row = text(from.row.text)
            FlatInFeaturesOnFolders.startInFeaturesOnFolders(to)
            FlatInFeaturesOnFolders.addVariant(to, FlatInFeaturesOnFoldersVariant.Press)
            FlatInFeaturesOnFolders.addRow(to, row)
            FlatInFeaturesOnFolders.endInFeaturesOnFolders(to)
        }
        is OnFoldersOfFeatures.Approve -> {
            FlatInFeaturesOnFolders.startInFeaturesOnFolders(to)
            FlatInFeaturesOnFolders.addVariant(to, FlatInFeaturesOnFoldersVariant.Approve)
            FlatInFeaturesOnFolders.addSheet(to, from.sheet.number)
            FlatInFeaturesOnFolders.endInFeaturesOnFolders(to)
        }
        OnFoldersOfFeatures.Dismiss -> {
            FlatInFeaturesOnFolders.startInFeaturesOnFolders(to)
            FlatInFeaturesOnFolders.addVariant(to, FlatInFeaturesOnFoldersVariant.Dismiss)
            FlatInFeaturesOnFolders.endInFeaturesOnFolders(to)
        }
    }

    fun inFeaturesOnHistory(from: OnHistoryOfFeatures): Int = when (from) {
        OnHistoryOfFeatures.Refresh -> {
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.Refresh)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        OnHistoryOfFeatures.More -> {
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.More)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        is OnHistoryOfFeatures.ChooseBy -> {
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.ChooseBy)
            FlatInFeaturesOnHistory.addWhose(to, from.whose.ordinal)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        is OnHistoryOfFeatures.ChooseFonso -> {
            val fonso = from.fonso?.let { text(it.text) } ?: 0
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.ChooseFonso)
            FlatInFeaturesOnHistory.addFonso(to, fonso)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        OnHistoryOfFeatures.ShowAll -> {
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.ShowAll)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        is OnHistoryOfFeatures.Open -> {
            val row = text(from.row.text)
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.Open)
            FlatInFeaturesOnHistory.addRow(to, row)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        OnHistoryOfFeatures.Close -> {
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.Close)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        is OnHistoryOfFeatures.PressDelete -> {
            val computer = text(from.computer.text)
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.PressDelete)
            FlatInFeaturesOnHistory.addComputer(to, computer)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        is OnHistoryOfFeatures.Delete -> {
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.Delete)
            FlatInFeaturesOnHistory.addQuestion(to, from.question.number)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        OnHistoryOfFeatures.Dismiss -> {
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.Dismiss)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
        is OnHistoryOfFeatures.PutAway -> {
            val computer = text(from.computer.text)
            FlatInFeaturesOnHistory.startInFeaturesOnHistory(to)
            FlatInFeaturesOnHistory.addVariant(to, FlatInFeaturesOnHistoryVariant.PutAway)
            FlatInFeaturesOnHistory.addComputer(to, computer)
            FlatInFeaturesOnHistory.endInFeaturesOnHistory(to)
        }
    }

    fun inFeaturesOnProfile(from: OnProfileOfFeatures): Int = when (from) {
        is OnProfileOfFeatures.ShowsKnown -> {
            FlatInFeaturesOnProfile.startInFeaturesOnProfile(to)
            FlatInFeaturesOnProfile.addVariant(to, FlatInFeaturesOnProfileVariant.ShowsKnown)
            FlatInFeaturesOnProfile.addOn(to, from.on)
            FlatInFeaturesOnProfile.endInFeaturesOnProfile(to)
        }
        is OnProfileOfFeatures.Save -> {
            val change = all.profile.inProfileChange(from.change)
            FlatInFeaturesOnProfile.startInFeaturesOnProfile(to)
            FlatInFeaturesOnProfile.addVariant(to, FlatInFeaturesOnProfileVariant.Save)
            FlatInFeaturesOnProfile.addChange(to, change)
            FlatInFeaturesOnProfile.endInFeaturesOnProfile(to)
        }
    }

    fun inFeaturesOnReach(from: OnReachOfFeatures): Int = when (from) {
        is OnReachOfFeatures.GoTo -> {
            val reachAt = inFeaturesReachAt(from.reachAt)
            FlatInFeaturesOnReach.startInFeaturesOnReach(to)
            FlatInFeaturesOnReach.addVariant(to, FlatInFeaturesOnReachVariant.GoTo)
            FlatInFeaturesOnReach.addReachAt(to, reachAt)
            FlatInFeaturesOnReach.endInFeaturesOnReach(to)
        }
        OnReachOfFeatures.Look -> {
            FlatInFeaturesOnReach.startInFeaturesOnReach(to)
            FlatInFeaturesOnReach.addVariant(to, FlatInFeaturesOnReachVariant.Look)
            FlatInFeaturesOnReach.endInFeaturesOnReach(to)
        }
    }

    fun inFeaturesOnHiring(from: OnHiringOfFeatures): Int = when (from) {
        is OnHiringOfFeatures.Look -> {
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Look)
            from.picker?.let { present { FlatInFeaturesOnHiring.addPicker(to, it.ordinal) } }
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.Search -> {
            val text = text(from.text)
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Search)
            FlatInFeaturesOnHiring.addText(to, text)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.Project -> {
            val id = text(from.id)
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Project)
            FlatInFeaturesOnHiring.addId(to, id)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.Workspace -> {
            val workspaceId = from.id?.let { text(it) } ?: 0
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Workspace)
            FlatInFeaturesOnHiring.addWorkspaceId(to, workspaceId)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.WorkspaceHead -> {
            val id = text(from.id)
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.WorkspaceHead)
            FlatInFeaturesOnHiring.addId(to, id)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.Make -> {
            val value = inFeaturesPlaceToMake(from.value)
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Make)
            FlatInFeaturesOnHiring.addValue(to, value)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.Computer -> {
            val key = text(from.key.text)
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Computer)
            FlatInFeaturesOnHiring.addKey(to, key)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.Typed -> {
            val text = text(from.text.text)
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Typed)
            FlatInFeaturesOnHiring.addField(to, from.field.ordinal)
            FlatInFeaturesOnHiring.addNumber(to, from.number)
            FlatInFeaturesOnHiring.addText(to, text)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.Persona -> {
            val id = text(from.id)
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Persona)
            FlatInFeaturesOnHiring.addId(to, id)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        OnHiringOfFeatures.ProposedPersona -> {
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.ProposedPersona)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.ReportsTo -> {
            val fonso = from.fonso?.let { text(it.text) } ?: 0
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.ReportsTo)
            FlatInFeaturesOnHiring.addFonso(to, fonso)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.Runner -> {
            val id = text(from.id)
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Runner)
            FlatInFeaturesOnHiring.addId(to, id)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.Model -> {
            val provider = text(from.provider)
            val model = text(from.model)
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Model)
            FlatInFeaturesOnHiring.addProvider(to, provider)
            FlatInFeaturesOnHiring.addModel(to, model)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        OnHiringOfFeatures.Another -> {
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Another)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.Looks -> {
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Looks)
            FlatInFeaturesOnHiring.addOpen(to, from.open)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.Kind -> {
            val kind = text(from.kind)
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Kind)
            FlatInFeaturesOnHiring.addKind(to, kind)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.Hire -> {
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Hire)
            FlatInFeaturesOnHiring.addPage(to, from.page)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        OnHiringOfFeatures.TryAgain -> {
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.TryAgain)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        OnHiringOfFeatures.Back -> {
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Back)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        OnHiringOfFeatures.Seen -> {
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.Seen)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.TryAgainOf -> {
            val key = text(from.key)
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.TryAgainOf)
            FlatInFeaturesOnHiring.addKey(to, key)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
        is OnHiringOfFeatures.SeenOf -> {
            val key = text(from.key)
            FlatInFeaturesOnHiring.startInFeaturesOnHiring(to)
            FlatInFeaturesOnHiring.addVariant(to, FlatInFeaturesOnHiringVariant.SeenOf)
            FlatInFeaturesOnHiring.addKey(to, key)
            FlatInFeaturesOnHiring.endInFeaturesOnHiring(to)
        }
    }

    fun inFeaturesOnSetup(from: OnSetupOfFeatures): Int = when (from) {
        is OnSetupOfFeatures.Turn -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.Turn)
            FlatInFeaturesOnSetup.addPlace(to, from.place.ordinal)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.Zone -> {
            val zone = all.setup.inSetupZone(from.zone)
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.Zone)
            FlatInFeaturesOnSetup.addZone(to, zone)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        OnSetupOfFeatures.ReadAnew -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.ReadAnew)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        OnSetupOfFeatures.OpenPlan -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.OpenPlan)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        OnSetupOfFeatures.ClosePlan -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.ClosePlan)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.Apply -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.Apply)
            FlatInFeaturesOnSetup.addGeneration(to, from.generation)
            FlatInFeaturesOnSetup.addButton(to, from.button.ordinal)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        OnSetupOfFeatures.OpenMove -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.OpenMove)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        OnSetupOfFeatures.CloseMove -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.CloseMove)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.ChooseHarness -> {
            val harness = text(from.harness)
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.ChooseHarness)
            FlatInFeaturesOnSetup.addHarness(to, harness)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.ChooseModel -> {
            val model = all.setup.inSetupModel(from.model)
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.ChooseModel)
            FlatInFeaturesOnSetup.addModel(to, model)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        OnSetupOfFeatures.BackInMove -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.BackInMove)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.NoticeShown -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.NoticeShown)
            FlatInFeaturesOnSetup.addQuestion(to, from.question.number)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.Confirm -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.Confirm)
            FlatInFeaturesOnSetup.addQuestion(to, from.question.number)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.TryAgain -> {
            val switchIt = text(from.switch)
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.TryAgain)
            FlatInFeaturesOnSetup.addSwitchIt(to, switchIt)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.StopMove -> {
            val switchIt = text(from.switch)
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.StopMove)
            FlatInFeaturesOnSetup.addSwitchIt(to, switchIt)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.Quieten -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.Quieten)
            FlatInFeaturesOnSetup.addQuietKind(to, from.quietKind.ordinal)
            FlatInFeaturesOnSetup.addUntil(to, from.until.ordinal)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
        is OnSetupOfFeatures.EndQuiet -> {
            FlatInFeaturesOnSetup.startInFeaturesOnSetup(to)
            FlatInFeaturesOnSetup.addVariant(to, FlatInFeaturesOnSetupVariant.EndQuiet)
            FlatInFeaturesOnSetup.addQuietKind(to, from.quietKind.ordinal)
            FlatInFeaturesOnSetup.endInFeaturesOnSetup(to)
        }
    }

    fun inFeaturesOnJourney(from: OnJourneyOfFeatures): Int = when (from) {
        is OnJourneyOfFeatures.InFront -> {
            FlatInFeaturesOnJourney.startInFeaturesOnJourney(to)
            FlatInFeaturesOnJourney.addVariant(to, FlatInFeaturesOnJourneyVariant.InFront)
            FlatInFeaturesOnJourney.addOn(to, from.on)
            FlatInFeaturesOnJourney.endInFeaturesOnJourney(to)
        }
        OnJourneyOfFeatures.OpenSheet -> {
            FlatInFeaturesOnJourney.startInFeaturesOnJourney(to)
            FlatInFeaturesOnJourney.addVariant(to, FlatInFeaturesOnJourneyVariant.OpenSheet)
            FlatInFeaturesOnJourney.endInFeaturesOnJourney(to)
        }
        OnJourneyOfFeatures.CloseSheet -> {
            FlatInFeaturesOnJourney.startInFeaturesOnJourney(to)
            FlatInFeaturesOnJourney.addVariant(to, FlatInFeaturesOnJourneyVariant.CloseSheet)
            FlatInFeaturesOnJourney.endInFeaturesOnJourney(to)
        }
        OnJourneyOfFeatures.ReadAgain -> {
            FlatInFeaturesOnJourney.startInFeaturesOnJourney(to)
            FlatInFeaturesOnJourney.addVariant(to, FlatInFeaturesOnJourneyVariant.ReadAgain)
            FlatInFeaturesOnJourney.endInFeaturesOnJourney(to)
        }
        is OnJourneyOfFeatures.Pick -> {
            val member = text(from.member)
            FlatInFeaturesOnJourney.startInFeaturesOnJourney(to)
            FlatInFeaturesOnJourney.addVariant(to, FlatInFeaturesOnJourneyVariant.Pick)
            FlatInFeaturesOnJourney.addMember(to, member)
            FlatInFeaturesOnJourney.endInFeaturesOnJourney(to)
        }
        is OnJourneyOfFeatures.Start -> {
            FlatInFeaturesOnJourney.startInFeaturesOnJourney(to)
            FlatInFeaturesOnJourney.addVariant(to, FlatInFeaturesOnJourneyVariant.Start)
            FlatInFeaturesOnJourney.addStamp(to, from.stamp.number)
            FlatInFeaturesOnJourney.endInFeaturesOnJourney(to)
        }
        is OnJourneyOfFeatures.Stop -> {
            val cut = text(from.cut)
            FlatInFeaturesOnJourney.startInFeaturesOnJourney(to)
            FlatInFeaturesOnJourney.addVariant(to, FlatInFeaturesOnJourneyVariant.Stop)
            FlatInFeaturesOnJourney.addCut(to, cut)
            FlatInFeaturesOnJourney.endInFeaturesOnJourney(to)
        }
    }

    fun inFeaturesOnAutomations(from: OnAutomationsOfFeatures): Int = when (from) {
        is OnAutomationsOfFeatures.Review -> {
            val computer = text(from.computer.text)
            FlatInFeaturesOnAutomations.startInFeaturesOnAutomations(to)
            FlatInFeaturesOnAutomations.addVariant(to, FlatInFeaturesOnAutomationsVariant.Review)
            FlatInFeaturesOnAutomations.addComputer(to, computer)
            FlatInFeaturesOnAutomations.addSeen(to, from.seen)
            FlatInFeaturesOnAutomations.addAction(to, from.action.ordinal)
            FlatInFeaturesOnAutomations.endInFeaturesOnAutomations(to)
        }
        is OnAutomationsOfFeatures.Look -> {
            val view = all.automations.inAutomationsView(from.view)
            FlatInFeaturesOnAutomations.startInFeaturesOnAutomations(to)
            FlatInFeaturesOnAutomations.addVariant(to, FlatInFeaturesOnAutomationsVariant.Look)
            FlatInFeaturesOnAutomations.addView(to, view)
            FlatInFeaturesOnAutomations.endInFeaturesOnAutomations(to)
        }
        is OnAutomationsOfFeatures.MoreRemoved -> {
            val computer = text(from.computer.text)
            FlatInFeaturesOnAutomations.startInFeaturesOnAutomations(to)
            FlatInFeaturesOnAutomations.addVariant(to, FlatInFeaturesOnAutomationsVariant.MoreRemoved)
            FlatInFeaturesOnAutomations.addComputer(to, computer)
            FlatInFeaturesOnAutomations.endInFeaturesOnAutomations(to)
        }
        is OnAutomationsOfFeatures.OpenSheet -> {
            val automation = all.automations.inAutomationsAutomationKey(from.automation)
            FlatInFeaturesOnAutomations.startInFeaturesOnAutomations(to)
            FlatInFeaturesOnAutomations.addVariant(to, FlatInFeaturesOnAutomationsVariant.OpenSheet)
            FlatInFeaturesOnAutomations.addAutomation(to, automation)
            FlatInFeaturesOnAutomations.endInFeaturesOnAutomations(to)
        }
        OnAutomationsOfFeatures.CloseSheet -> {
            FlatInFeaturesOnAutomations.startInFeaturesOnAutomations(to)
            FlatInFeaturesOnAutomations.addVariant(to, FlatInFeaturesOnAutomationsVariant.CloseSheet)
            FlatInFeaturesOnAutomations.endInFeaturesOnAutomations(to)
        }
        OnAutomationsOfFeatures.ReadAgain -> {
            FlatInFeaturesOnAutomations.startInFeaturesOnAutomations(to)
            FlatInFeaturesOnAutomations.addVariant(to, FlatInFeaturesOnAutomationsVariant.ReadAgain)
            FlatInFeaturesOnAutomations.endInFeaturesOnAutomations(to)
        }
        is OnAutomationsOfFeatures.Press -> {
            val automation = all.automations.inAutomationsAutomationKey(from.automation)
            FlatInFeaturesOnAutomations.startInFeaturesOnAutomations(to)
            FlatInFeaturesOnAutomations.addVariant(to, FlatInFeaturesOnAutomationsVariant.Press)
            FlatInFeaturesOnAutomations.addAutomation(to, automation)
            FlatInFeaturesOnAutomations.addPressAction(to, from.action.ordinal)
            FlatInFeaturesOnAutomations.endInFeaturesOnAutomations(to)
        }
        is OnAutomationsOfFeatures.Confirm -> {
            FlatInFeaturesOnAutomations.startInFeaturesOnAutomations(to)
            FlatInFeaturesOnAutomations.addVariant(to, FlatInFeaturesOnAutomationsVariant.Confirm)
            FlatInFeaturesOnAutomations.addQuestion(to, from.question.number)
            FlatInFeaturesOnAutomations.endInFeaturesOnAutomations(to)
        }
        OnAutomationsOfFeatures.Dismiss -> {
            FlatInFeaturesOnAutomations.startInFeaturesOnAutomations(to)
            FlatInFeaturesOnAutomations.addVariant(to, FlatInFeaturesOnAutomationsVariant.Dismiss)
            FlatInFeaturesOnAutomations.endInFeaturesOnAutomations(to)
        }
    }

    fun inFeaturesOnProject(from: OnProjectOfFeatures): Int = when (from) {
        is OnProjectOfFeatures.Choose -> {
            val subject = all.project.inProjectSubject(from.subject)
            FlatInFeaturesOnProject.startInFeaturesOnProject(to)
            FlatInFeaturesOnProject.addVariant(to, FlatInFeaturesOnProjectVariant.Choose)
            FlatInFeaturesOnProject.addSubject(to, subject)
            FlatInFeaturesOnProject.endInFeaturesOnProject(to)
        }
        is OnProjectOfFeatures.Confirm -> {
            FlatInFeaturesOnProject.startInFeaturesOnProject(to)
            FlatInFeaturesOnProject.addVariant(to, FlatInFeaturesOnProjectVariant.Confirm)
            FlatInFeaturesOnProject.addQuestion(to, from.question.number)
            FlatInFeaturesOnProject.endInFeaturesOnProject(to)
        }
        OnProjectOfFeatures.Dismiss -> {
            FlatInFeaturesOnProject.startInFeaturesOnProject(to)
            FlatInFeaturesOnProject.addVariant(to, FlatInFeaturesOnProjectVariant.Dismiss)
            FlatInFeaturesOnProject.endInFeaturesOnProject(to)
        }
        OnProjectOfFeatures.CheckStatus -> {
            FlatInFeaturesOnProject.startInFeaturesOnProject(to)
            FlatInFeaturesOnProject.addVariant(to, FlatInFeaturesOnProjectVariant.CheckStatus)
            FlatInFeaturesOnProject.endInFeaturesOnProject(to)
        }
    }

    fun inFeaturesOnMakeup(from: OnMakeupOfFeatures): Int = when (from) {
        is OnMakeupOfFeatures.Opens -> {
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.Opens)
            FlatInFeaturesOnMakeup.addTab(to, from.tab.ordinal)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        OnMakeupOfFeatures.Leaves -> {
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.Leaves)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        is OnMakeupOfFeatures.Shows -> {
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.Shows)
            FlatInFeaturesOnMakeup.addTab(to, from.tab.ordinal)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        is OnMakeupOfFeatures.OpensTool -> {
            val tag = from.tag?.let { text(it) } ?: 0
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.OpensTool)
            FlatInFeaturesOnMakeup.addTag(to, tag)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        is OnMakeupOfFeatures.Changes -> {
            val tap = all.makeup.inMakeupTap(from.tap)
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.Changes)
            FlatInFeaturesOnMakeup.addTap(to, tap)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        is OnMakeupOfFeatures.OpensAbility -> {
            val id = text(from.id)
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.OpensAbility)
            FlatInFeaturesOnMakeup.addId(to, id)
            FlatInFeaturesOnMakeup.addIsOpen(to, from.isOpen)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        is OnMakeupOfFeatures.Searches -> {
            val ability = text(from.ability)
            val section = text(from.section)
            val text = text(from.text)
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.Searches)
            FlatInFeaturesOnMakeup.addAbility(to, ability)
            FlatInFeaturesOnMakeup.addSection(to, section)
            FlatInFeaturesOnMakeup.addText(to, text)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        OnMakeupOfFeatures.Save -> {
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.Save)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        is OnMakeupOfFeatures.Signs -> {
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.Signs)
            FlatInFeaturesOnMakeup.addQuestion(to, from.question.number)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        is OnMakeupOfFeatures.ClosesSheet -> {
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.ClosesSheet)
            FlatInFeaturesOnMakeup.addQuestion(to, from.question.number)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
        OnMakeupOfFeatures.Discard -> {
            FlatInFeaturesOnMakeup.startInFeaturesOnMakeup(to)
            FlatInFeaturesOnMakeup.addVariant(to, FlatInFeaturesOnMakeupVariant.Discard)
            FlatInFeaturesOnMakeup.endInFeaturesOnMakeup(to)
        }
    }

    fun inFeaturesOnMakeupPreview(from: OnMakeupPreviewOfFeatures): Int = when (from) {
        is OnMakeupPreviewOfFeatures.Shows -> {
            FlatInFeaturesOnMakeupPreview.startInFeaturesOnMakeupPreview(to)
            FlatInFeaturesOnMakeupPreview.addVariant(to, FlatInFeaturesOnMakeupPreviewVariant.Shows)
            FlatInFeaturesOnMakeupPreview.addTab(to, from.tab.ordinal)
            FlatInFeaturesOnMakeupPreview.endInFeaturesOnMakeupPreview(to)
        }
        OnMakeupPreviewOfFeatures.TryAgain -> {
            FlatInFeaturesOnMakeupPreview.startInFeaturesOnMakeupPreview(to)
            FlatInFeaturesOnMakeupPreview.addVariant(to, FlatInFeaturesOnMakeupPreviewVariant.TryAgain)
            FlatInFeaturesOnMakeupPreview.endInFeaturesOnMakeupPreview(to)
        }
    }

    fun inFeaturesOnQuotas(from: OnQuotasOfFeatures): Int = when (from) {
        is OnQuotasOfFeatures.Open -> {
            val account = all.quotas.inQuotasAccountKey(from.account)
            FlatInFeaturesOnQuotas.startInFeaturesOnQuotas(to)
            FlatInFeaturesOnQuotas.addVariant(to, FlatInFeaturesOnQuotasVariant.Open)
            FlatInFeaturesOnQuotas.addAccount(to, account)
            FlatInFeaturesOnQuotas.endInFeaturesOnQuotas(to)
        }
        OnQuotasOfFeatures.Close -> {
            FlatInFeaturesOnQuotas.startInFeaturesOnQuotas(to)
            FlatInFeaturesOnQuotas.addVariant(to, FlatInFeaturesOnQuotasVariant.Close)
            FlatInFeaturesOnQuotas.endInFeaturesOnQuotas(to)
        }
        OnQuotasOfFeatures.Refresh -> {
            FlatInFeaturesOnQuotas.startInFeaturesOnQuotas(to)
            FlatInFeaturesOnQuotas.addVariant(to, FlatInFeaturesOnQuotasVariant.Refresh)
            FlatInFeaturesOnQuotas.endInFeaturesOnQuotas(to)
        }
        is OnQuotasOfFeatures.Touched -> {
            FlatInFeaturesOnQuotas.startInFeaturesOnQuotas(to)
            FlatInFeaturesOnQuotas.addVariant(to, FlatInFeaturesOnQuotasVariant.Touched)
            FlatInFeaturesOnQuotas.addOn(to, from.on)
            FlatInFeaturesOnQuotas.endInFeaturesOnQuotas(to)
        }
        is OnQuotasOfFeatures.Held -> {
            val account = all.quotas.inQuotasAccountKey(from.account)
            val kind = from.kind?.let { all.quotas.inQuotasResetKind(it) } ?: 0
            FlatInFeaturesOnQuotas.startInFeaturesOnQuotas(to)
            FlatInFeaturesOnQuotas.addVariant(to, FlatInFeaturesOnQuotasVariant.Held)
            FlatInFeaturesOnQuotas.addAccount(to, account)
            FlatInFeaturesOnQuotas.addKind(to, kind)
            FlatInFeaturesOnQuotas.endInFeaturesOnQuotas(to)
        }
    }

    fun inFeaturesOnCatalog(from: OnCatalogOfFeatures): Int = when (from) {
        is OnCatalogOfFeatures.Looks -> {
            val view = all.catalog.inCatalogView(from.view)
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.Looks)
            FlatInFeaturesOnCatalog.addView(to, view)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.InSight -> {
            val packages = places(from.packages) { all.catalog.inCatalogPackageId(it) }
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.InSight)
            FlatInFeaturesOnCatalog.addPackages(to, packages)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        OnCatalogOfFeatures.TryAgain -> {
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.TryAgain)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.OpenPackage -> {
            val packageIt = all.catalog.inCatalogPackageId(from.`package`)
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.OpenPackage)
            FlatInFeaturesOnCatalog.addPackageIt(to, packageIt)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        OnCatalogOfFeatures.ClosePackage -> {
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.ClosePackage)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.TapSwitch -> {
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.TapSwitch)
            FlatInFeaturesOnCatalog.addSeen(to, from.seen.number)
            FlatInFeaturesOnCatalog.addOn(to, from.on)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.Review -> {
            val asked = all.install.inInstallAsked(from.asked)
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.Review)
            FlatInFeaturesOnCatalog.addAsked(to, asked)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        OnCatalogOfFeatures.CloseSheet -> {
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.CloseSheet)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.Yes -> {
            val drawn = inFeaturesDrawn(from.drawn)
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.Yes)
            FlatInFeaturesOnCatalog.addDrawn(to, drawn)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.Choose -> {
            val list = text(from.list)
            val choice = text(from.choice)
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.Choose)
            FlatInFeaturesOnCatalog.addVersion(to, from.version.number)
            FlatInFeaturesOnCatalog.addList(to, list)
            FlatInFeaturesOnCatalog.addChoice(to, choice)
            FlatInFeaturesOnCatalog.addOn(to, from.on)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.TickAccess -> {
            val tickAccessPackageIt = text(from.`package`)
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.TickAccess)
            FlatInFeaturesOnCatalog.addVersion(to, from.version.number)
            FlatInFeaturesOnCatalog.addTickAccessPackageIt(to, tickAccessPackageIt)
            FlatInFeaturesOnCatalog.addOn(to, from.on)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.RowsWereRead -> {
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.RowsWereRead)
            FlatInFeaturesOnCatalog.addRows(to, from.rows.number)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        OnCatalogOfFeatures.ReadTicksAgain -> {
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.ReadTicksAgain)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        OnCatalogOfFeatures.CheckAgain -> {
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.CheckAgain)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.OpenSource -> {
            val openSourcePackageIt = text(from.`package`)
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.OpenSource)
            FlatInFeaturesOnCatalog.addVersion(to, from.version.number)
            FlatInFeaturesOnCatalog.addOpenSourcePackageIt(to, openSourcePackageIt)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        is OnCatalogOfFeatures.OpenFiles -> {
            val openFilesPackageIt = text(from.`package`)
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.OpenFiles)
            FlatInFeaturesOnCatalog.addVersion(to, from.version.number)
            FlatInFeaturesOnCatalog.addOpenFilesPackageIt(to, openFilesPackageIt)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        OnCatalogOfFeatures.ReadAgain -> {
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.ReadAgain)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
        OnCatalogOfFeatures.CloseText -> {
            FlatInFeaturesOnCatalog.startInFeaturesOnCatalog(to)
            FlatInFeaturesOnCatalog.addVariant(to, FlatInFeaturesOnCatalogVariant.CloseText)
            FlatInFeaturesOnCatalog.endInFeaturesOnCatalog(to)
        }
    }

    fun inFeaturesDrawn(from: DrawnOfFeatures): Int {
        val review = text(from.review)
        val digest = text(from.digest)
        FlatInFeaturesDrawn.startInFeaturesDrawn(to)
        FlatInFeaturesDrawn.addVersion(to, from.version.number)
        FlatInFeaturesDrawn.addChoices(to, from.choices.number)
        FlatInFeaturesDrawn.addReview(to, review)
        FlatInFeaturesDrawn.addDigest(to, digest)
        return FlatInFeaturesDrawn.endInFeaturesDrawn(to)
    }

    fun inFeaturesOnConnections(from: OnConnectionsOfFeatures): Int = when (from) {
        is OnConnectionsOfFeatures.Goes -> {
            val connectionsAt = inFeaturesConnectionsAt(from.connectionsAt)
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.Goes)
            FlatInFeaturesOnConnections.addConnectionsAt(to, connectionsAt)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        OnConnectionsOfFeatures.Pull -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.Pull)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.Set -> {
            val action = text(from.action)
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.Set)
            FlatInFeaturesOnConnections.addAction(to, action)
            FlatInFeaturesOnConnections.addStamp(to, from.stamp.number)
            FlatInFeaturesOnConnections.addEffect(to, from.effect.ordinal)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.RemoveRule -> {
            val rule = text(from.rule)
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.RemoveRule)
            FlatInFeaturesOnConnections.addRule(to, rule)
            FlatInFeaturesOnConnections.addStamp(to, from.stamp.number)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.AskForAccess -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.AskForAccess)
            FlatInFeaturesOnConnections.addOn(to, from.on)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.OpenCard -> {
            val card = text(from.card)
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.OpenCard)
            FlatInFeaturesOnConnections.addCard(to, card)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        OnConnectionsOfFeatures.StartRule -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.StartRule)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.Draft -> {
            val edit = all.connections.inConnectionsEdit(from.edit)
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.Draft)
            FlatInFeaturesOnConnections.addEdit(to, edit)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.AddRule -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.AddRule)
            FlatInFeaturesOnConnections.addStamp(to, from.stamp.number)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        OnConnectionsOfFeatures.EndRule -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.EndRule)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.Signs -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.Signs)
            FlatInFeaturesOnConnections.addQuestion(to, from.question.number)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.ClosesSheet -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.ClosesSheet)
            FlatInFeaturesOnConnections.addQuestion(to, from.question.number)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.Choose -> {
            val tool = all.connections.inConnectionsToolKey(from.tool)
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.Choose)
            FlatInFeaturesOnConnections.addTool(to, tool)
            FlatInFeaturesOnConnections.addOn(to, from.on)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.Approve -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.Approve)
            FlatInFeaturesOnConnections.addStamp(to, from.stamp.number)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.SwitchTool -> {
            val tool = all.connections.inConnectionsToolKey(from.tool)
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.SwitchTool)
            FlatInFeaturesOnConnections.addTool(to, tool)
            FlatInFeaturesOnConnections.addOn(to, from.on)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.MoreUses -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.MoreUses)
            from.use?.let { present { FlatInFeaturesOnConnections.addUseIt(to, it.number) } }
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        OnConnectionsOfFeatures.HistoryAnew -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.HistoryAnew)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        is OnConnectionsOfFeatures.OpenUse -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.OpenUse)
            FlatInFeaturesOnConnections.addOpenUseUseIt(to, from.use.number)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
        OnConnectionsOfFeatures.CloseUse -> {
            FlatInFeaturesOnConnections.startInFeaturesOnConnections(to)
            FlatInFeaturesOnConnections.addVariant(to, FlatInFeaturesOnConnectionsVariant.CloseUse)
            FlatInFeaturesOnConnections.endInFeaturesOnConnections(to)
        }
    }

    fun inFeaturesOnRecovery(from: OnRecoveryOfFeatures): Int = when (from) {
        is OnRecoveryOfFeatures.Touch -> {
            FlatInFeaturesOnRecovery.startInFeaturesOnRecovery(to)
            FlatInFeaturesOnRecovery.addVariant(to, FlatInFeaturesOnRecoveryVariant.Touch)
            FlatInFeaturesOnRecovery.addPage(to, from.page.number)
            FlatInFeaturesOnRecovery.addTouch(to, from.touch.ordinal)
            FlatInFeaturesOnRecovery.endInFeaturesOnRecovery(to)
        }
        OnRecoveryOfFeatures.Choose -> {
            FlatInFeaturesOnRecovery.startInFeaturesOnRecovery(to)
            FlatInFeaturesOnRecovery.addVariant(to, FlatInFeaturesOnRecoveryVariant.Choose)
            FlatInFeaturesOnRecovery.endInFeaturesOnRecovery(to)
        }
        OnRecoveryOfFeatures.Back -> {
            FlatInFeaturesOnRecovery.startInFeaturesOnRecovery(to)
            FlatInFeaturesOnRecovery.addVariant(to, FlatInFeaturesOnRecoveryVariant.Back)
            FlatInFeaturesOnRecovery.endInFeaturesOnRecovery(to)
        }
    }

    fun inFeaturesOnArtifacts(from: OnArtifactsOfFeatures): Int = when (from) {
        is OnArtifactsOfFeatures.InFront -> {
            FlatInFeaturesOnArtifacts.startInFeaturesOnArtifacts(to)
            FlatInFeaturesOnArtifacts.addVariant(to, FlatInFeaturesOnArtifactsVariant.InFront)
            FlatInFeaturesOnArtifacts.addOn(to, from.on)
            FlatInFeaturesOnArtifacts.endInFeaturesOnArtifacts(to)
        }
        OnArtifactsOfFeatures.Older -> {
            FlatInFeaturesOnArtifacts.startInFeaturesOnArtifacts(to)
            FlatInFeaturesOnArtifacts.addVariant(to, FlatInFeaturesOnArtifactsVariant.Older)
            FlatInFeaturesOnArtifacts.endInFeaturesOnArtifacts(to)
        }
        OnArtifactsOfFeatures.TryAgain -> {
            FlatInFeaturesOnArtifacts.startInFeaturesOnArtifacts(to)
            FlatInFeaturesOnArtifacts.addVariant(to, FlatInFeaturesOnArtifactsVariant.TryAgain)
            FlatInFeaturesOnArtifacts.endInFeaturesOnArtifacts(to)
        }
    }

    fun inFeaturesOnWorker(from: OnWorkerOfFeatures): Int = when (from) {
        is OnWorkerOfFeatures.Press -> {
            FlatInFeaturesOnWorker.startInFeaturesOnWorker(to)
            FlatInFeaturesOnWorker.addVariant(to, FlatInFeaturesOnWorkerVariant.Press)
            FlatInFeaturesOnWorker.addAction(to, from.action.ordinal)
            FlatInFeaturesOnWorker.addMark(to, from.mark)
            FlatInFeaturesOnWorker.endInFeaturesOnWorker(to)
        }
        OnWorkerOfFeatures.Dismiss -> {
            FlatInFeaturesOnWorker.startInFeaturesOnWorker(to)
            FlatInFeaturesOnWorker.addVariant(to, FlatInFeaturesOnWorkerVariant.Dismiss)
            FlatInFeaturesOnWorker.endInFeaturesOnWorker(to)
        }
        is OnWorkerOfFeatures.Confirm -> {
            val loss = from.loss?.let { all.worker.inWorkerLoss(it) } ?: 0
            FlatInFeaturesOnWorker.startInFeaturesOnWorker(to)
            FlatInFeaturesOnWorker.addVariant(to, FlatInFeaturesOnWorkerVariant.Confirm)
            FlatInFeaturesOnWorker.addMark(to, from.mark)
            FlatInFeaturesOnWorker.addLoss(to, loss)
            FlatInFeaturesOnWorker.endInFeaturesOnWorker(to)
        }
    }

    fun inFeaturesOnRestore(from: OnRestoreOfFeatures): Int = when (from) {
        is OnRestoreOfFeatures.SetDone -> {
            val run = text(from.run)
            val id = text(from.id)
            FlatInFeaturesOnRestore.startInFeaturesOnRestore(to)
            FlatInFeaturesOnRestore.addVariant(to, FlatInFeaturesOnRestoreVariant.SetDone)
            FlatInFeaturesOnRestore.addRun(to, run)
            FlatInFeaturesOnRestore.addId(to, id)
            FlatInFeaturesOnRestore.addDone(to, from.done)
            FlatInFeaturesOnRestore.endInFeaturesOnRestore(to)
        }
    }

    fun inFeaturesOnComputerDevices(from: OnComputerDevicesOfFeatures): Int = when (from) {
        is OnComputerDevicesOfFeatures.Save -> {
            val name = text(from.name)
            FlatInFeaturesOnComputerDevices.startInFeaturesOnComputerDevices(to)
            FlatInFeaturesOnComputerDevices.addVariant(to, FlatInFeaturesOnComputerDevicesVariant.Save)
            FlatInFeaturesOnComputerDevices.addHandle(to, from.handle)
            FlatInFeaturesOnComputerDevices.addName(to, name)
            FlatInFeaturesOnComputerDevices.endInFeaturesOnComputerDevices(to)
        }
        is OnComputerDevicesOfFeatures.Unpair -> {
            FlatInFeaturesOnComputerDevices.startInFeaturesOnComputerDevices(to)
            FlatInFeaturesOnComputerDevices.addVariant(to, FlatInFeaturesOnComputerDevicesVariant.Unpair)
            FlatInFeaturesOnComputerDevices.addHandle(to, from.handle)
            FlatInFeaturesOnComputerDevices.endInFeaturesOnComputerDevices(to)
        }
        is OnComputerDevicesOfFeatures.Confirm -> {
            FlatInFeaturesOnComputerDevices.startInFeaturesOnComputerDevices(to)
            FlatInFeaturesOnComputerDevices.addVariant(to, FlatInFeaturesOnComputerDevicesVariant.Confirm)
            FlatInFeaturesOnComputerDevices.addHandle(to, from.handle)
            FlatInFeaturesOnComputerDevices.endInFeaturesOnComputerDevices(to)
        }
        is OnComputerDevicesOfFeatures.Cancel -> {
            FlatInFeaturesOnComputerDevices.startInFeaturesOnComputerDevices(to)
            FlatInFeaturesOnComputerDevices.addVariant(to, FlatInFeaturesOnComputerDevicesVariant.Cancel)
            FlatInFeaturesOnComputerDevices.addHandle(to, from.handle)
            FlatInFeaturesOnComputerDevices.endInFeaturesOnComputerDevices(to)
        }
        is OnComputerDevicesOfFeatures.PairThem -> {
            FlatInFeaturesOnComputerDevices.startInFeaturesOnComputerDevices(to)
            FlatInFeaturesOnComputerDevices.addVariant(to, FlatInFeaturesOnComputerDevicesVariant.PairThem)
            FlatInFeaturesOnComputerDevices.addHandle(to, from.handle)
            FlatInFeaturesOnComputerDevices.endInFeaturesOnComputerDevices(to)
        }
        OnComputerDevicesOfFeatures.Refresh -> {
            FlatInFeaturesOnComputerDevices.startInFeaturesOnComputerDevices(to)
            FlatInFeaturesOnComputerDevices.addVariant(to, FlatInFeaturesOnComputerDevicesVariant.Refresh)
            FlatInFeaturesOnComputerDevices.endInFeaturesOnComputerDevices(to)
        }
        is OnComputerDevicesOfFeatures.Visible -> {
            FlatInFeaturesOnComputerDevices.startInFeaturesOnComputerDevices(to)
            FlatInFeaturesOnComputerDevices.addVariant(to, FlatInFeaturesOnComputerDevicesVariant.Visible)
            FlatInFeaturesOnComputerDevices.addVisible(to, from.visible)
            FlatInFeaturesOnComputerDevices.endInFeaturesOnComputerDevices(to)
        }
        OnComputerDevicesOfFeatures.AskAgain -> {
            FlatInFeaturesOnComputerDevices.startInFeaturesOnComputerDevices(to)
            FlatInFeaturesOnComputerDevices.addVariant(to, FlatInFeaturesOnComputerDevicesVariant.AskAgain)
            FlatInFeaturesOnComputerDevices.endInFeaturesOnComputerDevices(to)
        }
    }

    fun inFeaturesOnAllComputers(from: OnAllComputersOfFeatures): Int = when (from) {
        is OnAllComputersOfFeatures.Comes -> {
            val at = all.computers.inComputersAt(from.at)
            FlatInFeaturesOnAllComputers.startInFeaturesOnAllComputers(to)
            FlatInFeaturesOnAllComputers.addVariant(to, FlatInFeaturesOnAllComputersVariant.Comes)
            FlatInFeaturesOnAllComputers.addAt(to, at)
            FlatInFeaturesOnAllComputers.endInFeaturesOnAllComputers(to)
        }
        is OnAllComputersOfFeatures.Leaves -> {
            val at = all.computers.inComputersAt(from.at)
            FlatInFeaturesOnAllComputers.startInFeaturesOnAllComputers(to)
            FlatInFeaturesOnAllComputers.addVariant(to, FlatInFeaturesOnAllComputersVariant.Leaves)
            FlatInFeaturesOnAllComputers.addAt(to, at)
            FlatInFeaturesOnAllComputers.endInFeaturesOnAllComputers(to)
        }
        OnAllComputersOfFeatures.Refresh -> {
            FlatInFeaturesOnAllComputers.startInFeaturesOnAllComputers(to)
            FlatInFeaturesOnAllComputers.addVariant(to, FlatInFeaturesOnAllComputersVariant.Refresh)
            FlatInFeaturesOnAllComputers.endInFeaturesOnAllComputers(to)
        }
        is OnAllComputersOfFeatures.Unfold -> {
            val part = text(from.part)
            FlatInFeaturesOnAllComputers.startInFeaturesOnAllComputers(to)
            FlatInFeaturesOnAllComputers.addVariant(to, FlatInFeaturesOnAllComputersVariant.Unfold)
            FlatInFeaturesOnAllComputers.addPart(to, part)
            FlatInFeaturesOnAllComputers.addIsOpen(to, from.isOpen)
            FlatInFeaturesOnAllComputers.endInFeaturesOnAllComputers(to)
        }
    }

    private fun pairOfComputerKeyAndInProgramsProgram(from: Pair<ComputerKey, ProgramOfPrograms>): Int {
        val first = text(from.first.text)
        val second = all.programs.inProgramsProgram(from.second)
        FlatPairOfComputerKeyAndInProgramsProgram.startPairOfComputerKeyAndInProgramsProgram(to)
        FlatPairOfComputerKeyAndInProgramsProgram.addFirst(to, first)
        FlatPairOfComputerKeyAndInProgramsProgram.addSecond(to, second)
        return FlatPairOfComputerKeyAndInProgramsProgram.endPairOfComputerKeyAndInProgramsProgram(to)
    }
}
