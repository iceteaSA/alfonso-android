// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.SavedForm
import io.cortexkit.alfonso.bridge.TypedSecret
import io.cortexkit.alfonso.bridge.approval.RowsId as RowsIdOfApproval
import io.cortexkit.alfonso.bridge.automations.QuestionId as QuestionIdOfAutomations
import io.cortexkit.alfonso.bridge.catalog.SwitchId as SwitchIdOfCatalog
import io.cortexkit.alfonso.bridge.connections.Seen as SeenOfConnections
import io.cortexkit.alfonso.bridge.connections.Stamp as StampOfConnections
import io.cortexkit.alfonso.bridge.connections.UseId as UseIdOfConnections
import io.cortexkit.alfonso.bridge.features.ConnectionsAt as ConnectionsAtOfFeatures
import io.cortexkit.alfonso.bridge.features.ContextView as ContextViewOfFeatures
import io.cortexkit.alfonso.bridge.features.Drawn as DrawnOfFeatures
import io.cortexkit.alfonso.bridge.features.Input as InputOfFeatures
import io.cortexkit.alfonso.bridge.features.MailPlace as MailPlaceOfFeatures
import io.cortexkit.alfonso.bridge.features.OnAllComputers as OnAllComputersOfFeatures
import io.cortexkit.alfonso.bridge.features.OnArtifacts as OnArtifactsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnAutomations as OnAutomationsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnBudgets as OnBudgetsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnCatalog as OnCatalogOfFeatures
import io.cortexkit.alfonso.bridge.features.OnComputerDevices as OnComputerDevicesOfFeatures
import io.cortexkit.alfonso.bridge.features.OnConnections as OnConnectionsOfFeatures
import io.cortexkit.alfonso.bridge.features.OnContext as OnContextOfFeatures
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
import io.cortexkit.alfonso.bridge.features.Picker as PickerOfFeatures
import io.cortexkit.alfonso.bridge.features.PlaceToMake as PlaceToMakeOfFeatures
import io.cortexkit.alfonso.bridge.features.ReachAt as ReachAtOfFeatures
import io.cortexkit.alfonso.bridge.features.RefusedMessage as RefusedMessageOfFeatures
import io.cortexkit.alfonso.bridge.features.ReviewAction as ReviewActionOfFeatures
import io.cortexkit.alfonso.bridge.features.SignInsAt as SignInsAtOfFeatures
import io.cortexkit.alfonso.bridge.flat.InAutomationsAutomationKey as FlatInAutomationsAutomationKey
import io.cortexkit.alfonso.bridge.flat.InAutomationsView as FlatInAutomationsView
import io.cortexkit.alfonso.bridge.flat.InCatalogPackageId as FlatInCatalogPackageId
import io.cortexkit.alfonso.bridge.flat.InCatalogView as FlatInCatalogView
import io.cortexkit.alfonso.bridge.flat.InComputersAt as FlatInComputersAt
import io.cortexkit.alfonso.bridge.flat.InConnectionsConnectionKey as FlatInConnectionsConnectionKey
import io.cortexkit.alfonso.bridge.flat.InConnectionsEdit as FlatInConnectionsEdit
import io.cortexkit.alfonso.bridge.flat.InConnectionsToolKey as FlatInConnectionsToolKey
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKey as FlatInDetailsWorkKey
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
import io.cortexkit.alfonso.bridge.flat.InHiringPersonaPreview as FlatInHiringPersonaPreview
import io.cortexkit.alfonso.bridge.flat.InInstallAsked as FlatInInstallAsked
import io.cortexkit.alfonso.bridge.flat.InMailOnMail as FlatInMailOnMail
import io.cortexkit.alfonso.bridge.flat.InMakeupTap as FlatInMakeupTap
import io.cortexkit.alfonso.bridge.flat.InMembersDid as FlatInMembersDid
import io.cortexkit.alfonso.bridge.flat.InMembersOpen as FlatInMembersOpen
import io.cortexkit.alfonso.bridge.flat.InNoticesDoes as FlatInNoticesDoes
import io.cortexkit.alfonso.bridge.flat.InNoticesNoticeKey as FlatInNoticesNoticeKey
import io.cortexkit.alfonso.bridge.flat.InPanelOnPanel as FlatInPanelOnPanel
import io.cortexkit.alfonso.bridge.flat.InProfileChange as FlatInProfileChange
import io.cortexkit.alfonso.bridge.flat.InProgramsProgram as FlatInProgramsProgram
import io.cortexkit.alfonso.bridge.flat.InProgramsShown as FlatInProgramsShown
import io.cortexkit.alfonso.bridge.flat.InProjectSubject as FlatInProjectSubject
import io.cortexkit.alfonso.bridge.flat.InQuotasAccountKey as FlatInQuotasAccountKey
import io.cortexkit.alfonso.bridge.flat.InQuotasResetKind as FlatInQuotasResetKind
import io.cortexkit.alfonso.bridge.flat.InSecretsCardKey as FlatInSecretsCardKey
import io.cortexkit.alfonso.bridge.flat.InSecretsEdit as FlatInSecretsEdit
import io.cortexkit.alfonso.bridge.flat.InSecretsElsewhereKey as FlatInSecretsElsewhereKey
import io.cortexkit.alfonso.bridge.flat.InSecretsField as FlatInSecretsField
import io.cortexkit.alfonso.bridge.flat.InSecretsOnEdit as FlatInSecretsOnEdit
import io.cortexkit.alfonso.bridge.flat.InSecretsReportKey as FlatInSecretsReportKey
import io.cortexkit.alfonso.bridge.flat.InSecretsRowKey as FlatInSecretsRowKey
import io.cortexkit.alfonso.bridge.flat.InSecretsSeenEdit as FlatInSecretsSeenEdit
import io.cortexkit.alfonso.bridge.flat.InSetupModel as FlatInSetupModel
import io.cortexkit.alfonso.bridge.flat.InSetupZone as FlatInSetupZone
import io.cortexkit.alfonso.bridge.flat.InSigninsAction as FlatInSigninsAction
import io.cortexkit.alfonso.bridge.flat.InSigninsPlace as FlatInSigninsPlace
import io.cortexkit.alfonso.bridge.flat.InSigninsSeen as FlatInSigninsSeen
import io.cortexkit.alfonso.bridge.flat.InThreadsOnThread as FlatInThreadsOnThread
import io.cortexkit.alfonso.bridge.flat.InWorkerLoss as FlatInWorkerLoss
import io.cortexkit.alfonso.bridge.flat.PairOfComputerKeyAndInProgramsProgram as FlatPairOfComputerKeyAndInProgramsProgram
import io.cortexkit.alfonso.bridge.folders.RowKey as RowKeyOfFolders
import io.cortexkit.alfonso.bridge.folders.SheetId as SheetIdOfFolders
import io.cortexkit.alfonso.bridge.hiring.Words as WordsOfHiring
import io.cortexkit.alfonso.bridge.history.QuestionId as QuestionIdOfHistory
import io.cortexkit.alfonso.bridge.install.ChoicesVersion as ChoicesVersionOfInstall
import io.cortexkit.alfonso.bridge.install.Version as VersionOfInstall
import io.cortexkit.alfonso.bridge.journey.Stamp as StampOfJourney
import io.cortexkit.alfonso.bridge.permissions.QuestionId as QuestionIdOfPermissions
import io.cortexkit.alfonso.bridge.permissions.RowKey as RowKeyOfPermissions
import io.cortexkit.alfonso.bridge.programs.CardId as CardIdOfPrograms
import io.cortexkit.alfonso.bridge.programs.PageId as PageIdOfPrograms
import io.cortexkit.alfonso.bridge.project.QuestionId as QuestionIdOfProject
import io.cortexkit.alfonso.bridge.recovery.PageId as PageIdOfRecovery
import io.cortexkit.alfonso.bridge.secrets.SavingId as SavingIdOfSecrets
import io.cortexkit.alfonso.bridge.secrets.SheetId as SheetIdOfSecrets
import io.cortexkit.alfonso.bridge.setup.QuestionId as QuestionIdOfSetup
import io.cortexkit.alfonso.bridge.signins.SheetId as SheetIdOfSignins
import io.cortexkit.alfonso.bridge.verify.SheetId as SheetIdOfVerify

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class FeaturesUpReader(private val all: UpReader) {
    private val inFeaturesConnectionsAtHistoryOpenConnection = FlatInFeaturesOpenConnection()
    private val inFeaturesConnectionsAtOneOpenConnection = FlatInFeaturesOpenConnection()
    private val inFeaturesConnectionsAtToolsOpenConnection = FlatInFeaturesOpenConnection()
    private val inFeaturesInputAllComputersOnAllComputers = FlatInFeaturesOnAllComputers()
    private val inFeaturesInputArtifactsOnArtifacts = FlatInFeaturesOnArtifacts()
    private val inFeaturesInputAutomationsOnAutomations = FlatInFeaturesOnAutomations()
    private val inFeaturesInputBudgetsOnBudgets = FlatInFeaturesOnBudgets()
    private val inFeaturesInputCatalogOnCatalog = FlatInFeaturesOnCatalog()
    private val inFeaturesInputComputerDevicesOnComputerDevices = FlatInFeaturesOnComputerDevices()
    private val inFeaturesInputConnectionsOnConnections = FlatInFeaturesOnConnections()
    private val inFeaturesInputFoldersOnFolders = FlatInFeaturesOnFolders()
    private val inFeaturesInputHiringOnHiring = FlatInFeaturesOnHiring()
    private val inFeaturesInputHistoryOnHistory = FlatInFeaturesOnHistory()
    private val inFeaturesInputJourneyOnJourney = FlatInFeaturesOnJourney()
    private val inFeaturesInputMailOnMail = FlatInMailOnMail()
    private val inFeaturesInputMakeupOnMakeup = FlatInFeaturesOnMakeup()
    private val inFeaturesInputMakeupPreviewOnMakeupPreview = FlatInFeaturesOnMakeupPreview()
    private val inFeaturesInputMembersDid = FlatInMembersDid()
    private val inFeaturesInputNoticesDoes = FlatInNoticesDoes()
    private val inFeaturesInputPanelOnPanel = FlatInPanelOnPanel()
    private val inFeaturesInputProfileOnProfile = FlatInFeaturesOnProfile()
    private val inFeaturesInputProgramsOnPrograms = FlatInFeaturesOnPrograms()
    private val inFeaturesInputProjectOnProject = FlatInFeaturesOnProject()
    private val inFeaturesInputQuotasOnQuotas = FlatInFeaturesOnQuotas()
    private val inFeaturesInputReachOnReach = FlatInFeaturesOnReach()
    private val inFeaturesInputRecoveryOnRecovery = FlatInFeaturesOnRecovery()
    private val inFeaturesInputRestoreOnRestore = FlatInFeaturesOnRestore()
    private val inFeaturesInputRunOnRun = FlatInFeaturesOnRun()
    private val inFeaturesInputSecretsOnSecrets = FlatInFeaturesOnSecrets()
    private val inFeaturesInputSetupOnSetup = FlatInFeaturesOnSetup()
    private val inFeaturesInputShellsOnShells = FlatInFeaturesOnShells()
    private val inFeaturesInputSignInsOnSignIns = FlatInFeaturesOnSignIns()
    private val inFeaturesInputThreadsOnThread = FlatInThreadsOnThread()
    private val inFeaturesInputVerifyOnVerify = FlatInFeaturesOnVerify()
    private val inFeaturesInputWorkerOnWorker = FlatInFeaturesOnWorker()
    private val inFeaturesOnAllComputersComesAt = FlatInComputersAt()
    private val inFeaturesOnAllComputersLeavesAt = FlatInComputersAt()
    private val inFeaturesOnAutomationsLookView = FlatInAutomationsView()
    private val inFeaturesOnAutomationsOpenSheetAutomation = FlatInAutomationsAutomationKey()
    private val inFeaturesOnAutomationsPressAutomation = FlatInAutomationsAutomationKey()
    private val inFeaturesOnCatalogInSightPackages = FlatInCatalogPackageId()
    private val inFeaturesOnCatalogLooksView = FlatInCatalogView()
    private val inFeaturesOnCatalogOpenPackagePackageIt = FlatInCatalogPackageId()
    private val inFeaturesOnCatalogReviewAsked = FlatInInstallAsked()
    private val inFeaturesOnCatalogYesDrawn = FlatInFeaturesDrawn()
    private val inFeaturesOnConnectionsChooseTool = FlatInConnectionsToolKey()
    private val inFeaturesOnConnectionsDraftEdit = FlatInConnectionsEdit()
    private val inFeaturesOnConnectionsGoesConnectionsAt = FlatInFeaturesConnectionsAt()
    private val inFeaturesOnConnectionsSwitchToolTool = FlatInConnectionsToolKey()
    private val inFeaturesOnHiringMakeValue = FlatInFeaturesPlaceToMake()
    private val inFeaturesOnMakeupChangesTap = FlatInMakeupTap()
    private val inFeaturesOnProfileSaveChange = FlatInProfileChange()
    private val inFeaturesOnProgramsInSightList = FlatInProgramsShown()
    private val inFeaturesOnProgramsOpenSheetProgram = FlatInProgramsProgram()
    private val inFeaturesOnProgramsRefusedRefusedMessage = FlatInFeaturesRefusedMessage()
    private val inFeaturesOnProjectChooseSubject = FlatInProjectSubject()
    private val inFeaturesOnQuotasHeldAccount = FlatInQuotasAccountKey()
    private val inFeaturesOnQuotasHeldKind = FlatInQuotasResetKind()
    private val inFeaturesOnQuotasOpenAccount = FlatInQuotasAccountKey()
    private val inFeaturesOnReachGoToReachAt = FlatInFeaturesReachAt()
    private val inFeaturesOnSecretsDeleteCard = FlatInSecretsCardKey()
    private val inFeaturesOnSecretsDeleteElsewhereKey = FlatInSecretsElsewhereKey()
    private val inFeaturesOnSecretsEditCard = FlatInSecretsCardKey()
    private val inFeaturesOnSecretsEditsEdit = FlatInSecretsEdit()
    private val inFeaturesOnSecretsKeepCard = FlatInSecretsCardKey()
    private val inFeaturesOnSecretsKeepOnCard = FlatInSecretsCardKey()
    private val inFeaturesOnSecretsOnEditOnEdit = FlatInSecretsOnEdit()
    private val inFeaturesOnSecretsOnEditSeenEdit = FlatInSecretsSeenEdit()
    private val inFeaturesOnSecretsRevokeReportedReport = FlatInSecretsReportKey()
    private val inFeaturesOnSecretsRevokeRow = FlatInSecretsRowKey()
    private val inFeaturesOnSecretsShareCard = FlatInSecretsCardKey()
    private val inFeaturesOnSecretsTypesField = FlatInSecretsField()
    private val inFeaturesOnSetupChooseModelModel = FlatInSetupModel()
    private val inFeaturesOnSetupZoneZone = FlatInSetupZone()
    private val inFeaturesOnShellsLookAtPart = FlatInFeaturesPart()
    private val inFeaturesOnSignInsDoesAction = FlatInSigninsAction()
    private val inFeaturesOnSignInsDoesSeen = FlatInSigninsSeen()
    private val inFeaturesOnSignInsGoesSignInsAt = FlatInFeaturesSignInsAt()
    private val inFeaturesOnSignInsOpenCostSeen = FlatInSigninsSeen()
    private val inFeaturesOnSignInsOpenPlansSeen = FlatInSigninsSeen()
    private val inFeaturesOnSignInsOpenServiceKey = FlatInConnectionsConnectionKey()
    private val inFeaturesOnSignInsOpenVersionsSeen = FlatInSigninsSeen()
    private val inFeaturesOnWorkerConfirmLoss = FlatInWorkerLoss()
    private val inFeaturesOpenArtifactsOpenArtifacts = FlatInFeaturesOpenArtifacts()
    private val inFeaturesOpenAutomationsView = FlatInAutomationsView()
    private val inFeaturesOpenCatalogOpenCatalog = FlatInFeaturesOpenCatalog()
    private val inFeaturesOpenCatalogPackageIt = FlatInCatalogPackageId()
    private val inFeaturesOpenCatalogSheet = FlatInInstallAsked()
    private val inFeaturesOpenCatalogView = FlatInCatalogView()
    private val inFeaturesOpenComputerDevicesOpenComputerDevices = FlatInFeaturesOpenComputerDevices()
    private val inFeaturesOpenConnectionKey = FlatInConnectionsConnectionKey()
    private val inFeaturesOpenConnectionsConnectionsAt = FlatInFeaturesConnectionsAt()
    private val inFeaturesOpenContextOpenContext = FlatInFeaturesOpenContext()
    private val inFeaturesOpenHiringOpenHiring = FlatInFeaturesOpenHiring()
    private val inFeaturesOpenHistoryOpenHistory = FlatInFeaturesOpenHistory()
    private val inFeaturesOpenJourneyOpenJourney = FlatInFeaturesOpenJourney()
    private val inFeaturesOpenMailOpenMail = FlatInFeaturesOpenMail()
    private val inFeaturesOpenMakeupOpenMakeup = FlatInFeaturesOpenMakeup()
    private val inFeaturesOpenMakeupPreviewOpenMakeupPreview = FlatInFeaturesOpenMakeupPreview()
    private val inFeaturesOpenMakeupPreviewPersona = FlatInHiringPersonaPreview()
    private val inFeaturesOpenMembersOpen = FlatInMembersOpen()
    private val inFeaturesOpenNoticesOneNotice = FlatInNoticesNoticeKey()
    private val inFeaturesOpenNoticesOpenNotices = FlatInFeaturesOpenNotices()
    private val inFeaturesOpenPanelOpenPanel = FlatInFeaturesOpenPanel()
    private val inFeaturesOpenProfileOpenProfile = FlatInFeaturesOpenProfile()
    private val inFeaturesOpenProgramsInSight = FlatInProgramsShown()
    private val inFeaturesOpenProgramsOpenPrograms = FlatInFeaturesOpenPrograms()
    private val inFeaturesOpenProgramsRefused = FlatInFeaturesRefusedMessage()
    private val inFeaturesOpenProgramsSheet = FlatPairOfComputerKeyAndInProgramsProgram()
    private val inFeaturesOpenProjectOpenProject = FlatInFeaturesOpenProject()
    private val inFeaturesOpenQuotasAccount = FlatInQuotasAccountKey()
    private val inFeaturesOpenQuotasOpenQuotas = FlatInFeaturesOpenQuotas()
    private val inFeaturesOpenReachAt = FlatInFeaturesReachAt()
    private val inFeaturesOpenReachOpenReach = FlatInFeaturesOpenReach()
    private val inFeaturesOpenRecoveryOpenRecovery = FlatInFeaturesOpenRecovery()
    private val inFeaturesOpenRestoreOpenRestore = FlatInFeaturesOpenRestore()
    private val inFeaturesOpenRunOpenRun = FlatInFeaturesOpenRun()
    private val inFeaturesOpenSecretsOpenSecrets = FlatInFeaturesOpenSecrets()
    private val inFeaturesOpenSetupOpenSetup = FlatInFeaturesOpenSetup()
    private val inFeaturesOpenSetupZone = FlatInSetupZone()
    private val inFeaturesOpenShellsOpenShells = FlatInFeaturesOpenShells()
    private val inFeaturesOpenSignInsSignInsAt = FlatInFeaturesSignInsAt()
    private val inFeaturesOpenThreadsOpenThread = FlatInFeaturesOpenThread()
    private val inFeaturesOpenVerifyOpenVerify = FlatInFeaturesOpenVerify()
    private val inFeaturesOpenWorkerOpenWorker = FlatInFeaturesOpenWorker()
    private val inFeaturesOpenWorkerWork = FlatInDetailsWorkKey()
    private val inFeaturesRefusedMessageProgram = FlatInProgramsProgram()
    private val inFeaturesSignInsAtAccessPlace = FlatInSigninsPlace()
    private val inFeaturesSignInsAtComputersPlace = FlatInSigninsPlace()
    private val inFeaturesSignInsAtOnePlace = FlatInSigninsPlace()
    private val pairOfComputerKeyAndInProgramsProgramSecond = FlatInProgramsProgram()

    fun inFeaturesSignInsAt(from: FlatInFeaturesSignInsAt): SignInsAtOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesSignInsAtVariant.List -> SignInsAtOfFeatures.List
        FlatInFeaturesSignInsAtVariant.Computers -> SignInsAtOfFeatures.Computers(
            place = all.signins.inSigninsPlace(from.place(inFeaturesSignInsAtComputersPlace)),
        )
        FlatInFeaturesSignInsAtVariant.One -> SignInsAtOfFeatures.One(
            place = all.signins.inSigninsPlace(from.place(inFeaturesSignInsAtOnePlace)),
        )
        FlatInFeaturesSignInsAtVariant.Access -> SignInsAtOfFeatures.Access(
            place = all.signins.inSigninsPlace(from.place(inFeaturesSignInsAtAccessPlace)),
            grant = from.grant(),
        )
        FlatInFeaturesSignInsAtVariant.Credential -> SignInsAtOfFeatures.Credential(computer = ComputerKey(from.computer()), id = from.id())
        FlatInFeaturesSignInsAtVariant.Provider -> SignInsAtOfFeatures.Provider(
            provider = from.provider(),
            computer = from.providerComputer()?.let { ComputerKey(it) },
        )
        else -> throw BadBytes("SignInsAtOfFeatures $variant")
    }

    fun inFeaturesPart(from: FlatInFeaturesPart): PartOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesPartVariant.End -> PartOfFeatures.End
        FlatInFeaturesPartVariant.From -> PartOfFeatures.From(number = from.number())
        FlatInFeaturesPartVariant.Before -> PartOfFeatures.Before(number = from.number())
        else -> throw BadBytes("PartOfFeatures $variant")
    }

    fun inFeaturesReachAt(from: FlatInFeaturesReachAt): ReachAtOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesReachAtVariant.Services -> ReachAtOfFeatures.Services
        FlatInFeaturesReachAtVariant.Service -> ReachAtOfFeatures.Service(service = from.service())
        FlatInFeaturesReachAtVariant.Group -> ReachAtOfFeatures.Group(service = from.service(), group = from.group())
        else -> throw BadBytes("ReachAtOfFeatures $variant")
    }

    fun inFeaturesPicker(number: Int): PickerOfFeatures = PickerOfFeatures.entries[number]

    fun inFeaturesPlaceToMake(from: FlatInFeaturesPlaceToMake): PlaceToMakeOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesPlaceToMakeVariant.LikeTheFonso -> PlaceToMakeOfFeatures.LikeTheFonso
        FlatInFeaturesPlaceToMakeVariant.Project -> PlaceToMakeOfFeatures.Project(name = from.name())
        FlatInFeaturesPlaceToMakeVariant.Workspace -> PlaceToMakeOfFeatures.Workspace(name = from.name())
        else -> throw BadBytes("PlaceToMakeOfFeatures $variant")
    }

    fun inFeaturesReviewAction(number: Int): ReviewActionOfFeatures = ReviewActionOfFeatures.entries[number]

    fun inFeaturesConnectionsAt(from: FlatInFeaturesConnectionsAt): ConnectionsAtOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesConnectionsAtVariant.List -> ConnectionsAtOfFeatures.List
        FlatInFeaturesConnectionsAtVariant.One -> ConnectionsAtOfFeatures.One(
            openConnection = inFeaturesOpenConnection(from.openConnection(inFeaturesConnectionsAtOneOpenConnection)),
        )
        FlatInFeaturesConnectionsAtVariant.Tools -> ConnectionsAtOfFeatures.Tools(
            openConnection = inFeaturesOpenConnection(from.openConnection(inFeaturesConnectionsAtToolsOpenConnection)),
        )
        FlatInFeaturesConnectionsAtVariant.History -> ConnectionsAtOfFeatures.History(
            openConnection = inFeaturesOpenConnection(from.openConnection(inFeaturesConnectionsAtHistoryOpenConnection)),
        )
        else -> throw BadBytes("ConnectionsAtOfFeatures $variant")
    }

    fun inFeaturesOpenConnection(from: FlatInFeaturesOpenConnection): OpenConnectionOfFeatures = OpenConnectionOfFeatures(
        key = all.connections.inConnectionsConnectionKey(from.key(inFeaturesOpenConnectionKey)),
        seen = from.seenAsByteBuffer()?.let { SeenOfConnections(bytes(it)) },
    )

    fun inFeaturesOpenThread(from: FlatInFeaturesOpenThread): OpenThreadOfFeatures = OpenThreadOfFeatures(
        fonso = FonsoId(from.fonso()),
        other = FonsoId(from.other()),
        computer = ComputerKey(from.computer()),
        message = from.message(),
    )

    fun inFeaturesOpenWorker(from: FlatInFeaturesOpenWorker): OpenWorkerOfFeatures = OpenWorkerOfFeatures(
        fonso = FonsoId(from.fonso()),
        work = all.details.inDetailsWorkKey(from.work(inFeaturesOpenWorkerWork)),
    )

    fun inFeaturesOpen(from: FlatInFeaturesOpen): OpenOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOpenVariant.Programs -> OpenOfFeatures.Programs(
            openPrograms = inFeaturesOpenPrograms(from.openPrograms(inFeaturesOpenProgramsOpenPrograms)),
        )
        FlatInFeaturesOpenVariant.Run -> OpenOfFeatures.Run(openRun = inFeaturesOpenRun(from.openRun(inFeaturesOpenRunOpenRun)))
        FlatInFeaturesOpenVariant.Budgets -> OpenOfFeatures.Budgets
        FlatInFeaturesOpenVariant.SignIns -> OpenOfFeatures.SignIns(
            signInsAt = inFeaturesSignInsAt(from.signInsAt(inFeaturesOpenSignInsSignInsAt)),
        )
        FlatInFeaturesOpenVariant.Secrets -> OpenOfFeatures.Secrets(
            openSecrets = inFeaturesOpenSecrets(from.openSecrets(inFeaturesOpenSecretsOpenSecrets)),
        )
        FlatInFeaturesOpenVariant.Shells -> OpenOfFeatures.Shells(
            openShells = inFeaturesOpenShells(from.openShells(inFeaturesOpenShellsOpenShells)),
        )
        FlatInFeaturesOpenVariant.Verify -> OpenOfFeatures.Verify(
            openVerify = inFeaturesOpenVerify(from.openVerify(inFeaturesOpenVerifyOpenVerify)),
        )
        FlatInFeaturesOpenVariant.Folders -> OpenOfFeatures.Folders(computer = ComputerKey(from.computer()))
        FlatInFeaturesOpenVariant.History -> OpenOfFeatures.History(
            openHistory = inFeaturesOpenHistory(from.openHistory(inFeaturesOpenHistoryOpenHistory)),
        )
        FlatInFeaturesOpenVariant.Profile -> OpenOfFeatures.Profile(
            openProfile = inFeaturesOpenProfile(from.openProfile(inFeaturesOpenProfileOpenProfile)),
        )
        FlatInFeaturesOpenVariant.Reach -> OpenOfFeatures.Reach(
            openReach = inFeaturesOpenReach(from.openReach(inFeaturesOpenReachOpenReach)),
        )
        FlatInFeaturesOpenVariant.Hiring -> OpenOfFeatures.Hiring(
            openHiring = inFeaturesOpenHiring(from.openHiring(inFeaturesOpenHiringOpenHiring)),
        )
        FlatInFeaturesOpenVariant.Setup -> OpenOfFeatures.Setup(
            openSetup = inFeaturesOpenSetup(from.openSetup(inFeaturesOpenSetupOpenSetup)),
        )
        FlatInFeaturesOpenVariant.Journey -> OpenOfFeatures.Journey(
            openJourney = inFeaturesOpenJourney(from.openJourney(inFeaturesOpenJourneyOpenJourney)),
        )
        FlatInFeaturesOpenVariant.Automations -> OpenOfFeatures.Automations(
            view = all.automations.inAutomationsView(from.view(inFeaturesOpenAutomationsView)),
        )
        FlatInFeaturesOpenVariant.Project -> OpenOfFeatures.Project(
            openProject = inFeaturesOpenProject(from.openProject(inFeaturesOpenProjectOpenProject)),
        )
        FlatInFeaturesOpenVariant.Makeup -> OpenOfFeatures.Makeup(
            openMakeup = inFeaturesOpenMakeup(from.openMakeup(inFeaturesOpenMakeupOpenMakeup)),
        )
        FlatInFeaturesOpenVariant.MakeupPreview -> OpenOfFeatures.MakeupPreview(
            openMakeupPreview = inFeaturesOpenMakeupPreview(from.openMakeupPreview(inFeaturesOpenMakeupPreviewOpenMakeupPreview)),
        )
        FlatInFeaturesOpenVariant.Context -> OpenOfFeatures.Context(
            openContext = inFeaturesOpenContext(from.openContext(inFeaturesOpenContextOpenContext)),
        )
        FlatInFeaturesOpenVariant.Notices -> OpenOfFeatures.Notices(
            openNotices = inFeaturesOpenNotices(from.openNotices(inFeaturesOpenNoticesOpenNotices)),
        )
        FlatInFeaturesOpenVariant.Quotas -> OpenOfFeatures.Quotas(
            openQuotas = inFeaturesOpenQuotas(from.openQuotas(inFeaturesOpenQuotasOpenQuotas)),
        )
        FlatInFeaturesOpenVariant.Panel -> OpenOfFeatures.Panel(
            openPanel = inFeaturesOpenPanel(from.openPanel(inFeaturesOpenPanelOpenPanel)),
        )
        FlatInFeaturesOpenVariant.Catalog -> OpenOfFeatures.Catalog(
            openCatalog = inFeaturesOpenCatalog(from.openCatalog(inFeaturesOpenCatalogOpenCatalog)),
        )
        FlatInFeaturesOpenVariant.Connections -> OpenOfFeatures.Connections(
            connectionsAt = inFeaturesConnectionsAt(from.connectionsAt(inFeaturesOpenConnectionsConnectionsAt)),
        )
        FlatInFeaturesOpenVariant.Recovery -> OpenOfFeatures.Recovery(
            openRecovery = inFeaturesOpenRecovery(from.openRecovery(inFeaturesOpenRecoveryOpenRecovery)),
        )
        FlatInFeaturesOpenVariant.Threads -> OpenOfFeatures.Threads(
            openThread = inFeaturesOpenThread(from.openThread(inFeaturesOpenThreadsOpenThread)),
        )
        FlatInFeaturesOpenVariant.Artifacts -> OpenOfFeatures.Artifacts(
            openArtifacts = inFeaturesOpenArtifacts(from.openArtifacts(inFeaturesOpenArtifactsOpenArtifacts)),
        )
        FlatInFeaturesOpenVariant.Members -> OpenOfFeatures.Members(
            open = all.members.inMembersOpen(from.open(inFeaturesOpenMembersOpen)),
        )
        FlatInFeaturesOpenVariant.Worker -> OpenOfFeatures.Worker(
            openWorker = inFeaturesOpenWorker(from.openWorker(inFeaturesOpenWorkerOpenWorker)),
        )
        FlatInFeaturesOpenVariant.Restore -> OpenOfFeatures.Restore(
            openRestore = inFeaturesOpenRestore(from.openRestore(inFeaturesOpenRestoreOpenRestore)),
        )
        FlatInFeaturesOpenVariant.ComputerDevices -> OpenOfFeatures.ComputerDevices(
            openComputerDevices = inFeaturesOpenComputerDevices(from.openComputerDevices(inFeaturesOpenComputerDevicesOpenComputerDevices)),
        )
        FlatInFeaturesOpenVariant.Mail -> OpenOfFeatures.Mail(
            openMail = inFeaturesOpenMail(from.openMail(inFeaturesOpenMailOpenMail)),
        )
        FlatInFeaturesOpenVariant.AllComputers -> OpenOfFeatures.AllComputers
        else -> throw BadBytes("OpenOfFeatures $variant")
    }

    fun inFeaturesOpenPrograms(from: FlatInFeaturesOpenPrograms): OpenProgramsOfFeatures = OpenProgramsOfFeatures(
        refused = list(from.refusedLength()) { inFeaturesRefusedMessage(from.refused(inFeaturesOpenProgramsRefused, it)) },
        inSight = list(from.inSightLength()) { all.programs.inProgramsShown(from.inSight(inFeaturesOpenProgramsInSight, it)) },
        sheet = from.sheet(inFeaturesOpenProgramsSheet)?.let { pairOfComputerKeyAndInProgramsProgram(it) },
    )

    fun inFeaturesRefusedMessage(from: FlatInFeaturesRefusedMessage): RefusedMessageOfFeatures = RefusedMessageOfFeatures(
        card = CardIdOfPrograms(from.card()),
        computer = ComputerKey(from.computer()),
        program = from.program(inFeaturesRefusedMessageProgram)?.let { all.programs.inProgramsProgram(it) },
        harness = from.harness(),
        isBroken = from.isBroken(),
    )

    fun inFeaturesOpenRun(from: FlatInFeaturesOpenRun): OpenRunOfFeatures = OpenRunOfFeatures(
        computer = ComputerKey(from.computer()),
        run = from.run(),
        fonso = from.fonso()?.let { FonsoId(it) },
        text = from.text(),
    )

    fun inFeaturesOpenSecrets(from: FlatInFeaturesOpenSecrets): OpenSecretsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOpenSecretsVariant.List -> OpenSecretsOfFeatures.List
        FlatInFeaturesOpenSecretsVariant.Service -> OpenSecretsOfFeatures.Service(
            computer = ComputerKey(from.computer()),
            provider = from.provider(),
            connection = from.connection(),
        )
        else -> throw BadBytes("OpenSecretsOfFeatures $variant")
    }

    fun inFeaturesOpenShells(from: FlatInFeaturesOpenShells): OpenShellsOfFeatures = OpenShellsOfFeatures(
        fonso = FonsoId(from.fonso()),
    )

    fun inFeaturesOpenVerify(from: FlatInFeaturesOpenVerify): OpenVerifyOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOpenVerifyVariant.ByItself -> OpenVerifyOfFeatures.ByItself
        FlatInFeaturesOpenVerifyVariant.Alert -> OpenVerifyOfFeatures.Alert(
            computer = ComputerKey(from.computer()),
            reference = from.reference(),
            expiresAtMs = from.expiresAtMs(),
        )
        else -> throw BadBytes("OpenVerifyOfFeatures $variant")
    }

    fun inFeaturesOpenHistory(from: FlatInFeaturesOpenHistory): OpenHistoryOfFeatures = OpenHistoryOfFeatures(
        fonso = from.fonso()?.let { FonsoId(it) },
    )

    fun inFeaturesOpenProfile(from: FlatInFeaturesOpenProfile): OpenProfileOfFeatures = OpenProfileOfFeatures(
        showsKnown = from.showsKnown(),
    )

    fun inFeaturesOpenReach(from: FlatInFeaturesOpenReach): OpenReachOfFeatures = OpenReachOfFeatures(
        computer = ComputerKey(from.computer()),
        at = inFeaturesReachAt(from.at(inFeaturesOpenReachAt)),
    )

    fun inFeaturesOpenHiring(from: FlatInFeaturesOpenHiring): OpenHiringOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOpenHiringVariant.New -> OpenHiringOfFeatures.New(fonso = from.fonso()?.let { FonsoId(it) })
        FlatInFeaturesOpenHiringVariant.ChangeFirst -> OpenHiringOfFeatures.ChangeFirst(
            computer = ComputerKey(from.computer()),
            question = QuestionId(from.question()),
        )
        FlatInFeaturesOpenHiringVariant.Again -> OpenHiringOfFeatures.Again(saved = SavedForm(bytes(from.savedAsByteBuffer())))
        else -> throw BadBytes("OpenHiringOfFeatures $variant")
    }

    fun inFeaturesOpenSetup(from: FlatInFeaturesOpenSetup): OpenSetupOfFeatures = OpenSetupOfFeatures(
        fonso = FonsoId(from.fonso()),
        place = all.setup.inSetupPlace(from.place()),
        zone = all.setup.inSetupZone(from.zone(inFeaturesOpenSetupZone)),
    )

    fun inFeaturesOpenJourney(from: FlatInFeaturesOpenJourney): OpenJourneyOfFeatures = OpenJourneyOfFeatures(
        fonso = FonsoId(from.fonso()),
    )

    fun inFeaturesOpenProject(from: FlatInFeaturesOpenProject): OpenProjectOfFeatures = OpenProjectOfFeatures(
        computer = ComputerKey(from.computer()),
        project = from.project(),
    )

    fun inFeaturesOpenMakeup(from: FlatInFeaturesOpenMakeup): OpenMakeupOfFeatures = OpenMakeupOfFeatures(
        fonso = FonsoId(from.fonso()),
        tab = if (from.hasTab()) all.makeup.inMakeupTab(from.tab()) else null,
        draft = from.draftAsByteBuffer()?.let { bytes(it) },
    )

    fun inFeaturesOpenMakeupPreview(from: FlatInFeaturesOpenMakeupPreview): OpenMakeupPreviewOfFeatures = OpenMakeupPreviewOfFeatures(
        computer = ComputerKey(from.computer()),
        persona = all.hiring.inHiringPersonaPreview(from.persona(inFeaturesOpenMakeupPreviewPersona)),
        tab = all.makeup.inMakeupPreviewTab(from.tab()),
    )

    fun inFeaturesOpenContext(from: FlatInFeaturesOpenContext): OpenContextOfFeatures = OpenContextOfFeatures(
        fonso = FonsoId(from.fonso()),
        view = inFeaturesContextView(from.view()),
    )

    fun inFeaturesContextView(number: Int): ContextViewOfFeatures = ContextViewOfFeatures.entries[number]

    fun inFeaturesOpenNotices(from: FlatInFeaturesOpenNotices): OpenNoticesOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOpenNoticesVariant.List -> OpenNoticesOfFeatures.List
        FlatInFeaturesOpenNoticesVariant.One -> OpenNoticesOfFeatures.One(
            notice = all.notices.inNoticesNoticeKey(from.notice(inFeaturesOpenNoticesOneNotice)),
        )
        else -> throw BadBytes("OpenNoticesOfFeatures $variant")
    }

    fun inFeaturesOpenQuotas(from: FlatInFeaturesOpenQuotas): OpenQuotasOfFeatures = OpenQuotasOfFeatures(
        account = from.account(inFeaturesOpenQuotasAccount)?.let { all.quotas.inQuotasAccountKey(it) },
    )

    fun inFeaturesOpenPanel(from: FlatInFeaturesOpenPanel): OpenPanelOfFeatures = OpenPanelOfFeatures(
        fonso = FonsoId(from.fonso()),
    )

    fun inFeaturesOpenCatalog(from: FlatInFeaturesOpenCatalog): OpenCatalogOfFeatures = OpenCatalogOfFeatures(
        view = all.catalog.inCatalogView(from.view(inFeaturesOpenCatalogView)),
        `package` = from.packageIt(inFeaturesOpenCatalogPackageIt)?.let { all.catalog.inCatalogPackageId(it) },
        sheet = from.sheet(inFeaturesOpenCatalogSheet)?.let { all.install.inInstallAsked(it) },
    )

    fun inFeaturesOpenRecovery(from: FlatInFeaturesOpenRecovery): OpenRecoveryOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOpenRecoveryVariant.Card -> OpenRecoveryOfFeatures.Card(computer = ComputerKey(from.computer()), card = from.card())
        FlatInFeaturesOpenRecoveryVariant.File -> OpenRecoveryOfFeatures.File
        else -> throw BadBytes("OpenRecoveryOfFeatures $variant")
    }

    fun inFeaturesOpenArtifacts(from: FlatInFeaturesOpenArtifacts): OpenArtifactsOfFeatures = OpenArtifactsOfFeatures(
        fonso = FonsoId(from.fonso()),
        isInFront = from.isInFront(),
    )

    fun inFeaturesOpenRestore(from: FlatInFeaturesOpenRestore): OpenRestoreOfFeatures = OpenRestoreOfFeatures(
        computer = ComputerKey(from.computer()),
    )

    fun inFeaturesOpenComputerDevices(from: FlatInFeaturesOpenComputerDevices): OpenComputerDevicesOfFeatures = OpenComputerDevicesOfFeatures(
        computer = ComputerKey(from.computer()),
    )

    fun inFeaturesOpenMail(from: FlatInFeaturesOpenMail): OpenMailOfFeatures = OpenMailOfFeatures(
        fonso = FonsoId(from.fonso()),
        place = inFeaturesMailPlace(from.place()),
    )

    fun inFeaturesMailPlace(number: Int): MailPlaceOfFeatures = MailPlaceOfFeatures.entries[number]

    fun inFeaturesInput(from: FlatInFeaturesInput): InputOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesInputVariant.Programs -> InputOfFeatures.Programs(
            onPrograms = inFeaturesOnPrograms(from.onPrograms(inFeaturesInputProgramsOnPrograms)),
        )
        FlatInFeaturesInputVariant.Run -> InputOfFeatures.Run(onRun = inFeaturesOnRun(from.onRun(inFeaturesInputRunOnRun)))
        FlatInFeaturesInputVariant.Budgets -> InputOfFeatures.Budgets(
            onBudgets = inFeaturesOnBudgets(from.onBudgets(inFeaturesInputBudgetsOnBudgets)),
        )
        FlatInFeaturesInputVariant.SignIns -> InputOfFeatures.SignIns(
            onSignIns = inFeaturesOnSignIns(from.onSignIns(inFeaturesInputSignInsOnSignIns)),
        )
        FlatInFeaturesInputVariant.Secrets -> InputOfFeatures.Secrets(
            onSecrets = inFeaturesOnSecrets(from.onSecrets(inFeaturesInputSecretsOnSecrets)),
        )
        FlatInFeaturesInputVariant.Shells -> InputOfFeatures.Shells(
            onShells = inFeaturesOnShells(from.onShells(inFeaturesInputShellsOnShells)),
        )
        FlatInFeaturesInputVariant.Verify -> InputOfFeatures.Verify(
            onVerify = inFeaturesOnVerify(from.onVerify(inFeaturesInputVerifyOnVerify)),
        )
        FlatInFeaturesInputVariant.Folders -> InputOfFeatures.Folders(
            onFolders = inFeaturesOnFolders(from.onFolders(inFeaturesInputFoldersOnFolders)),
        )
        FlatInFeaturesInputVariant.History -> InputOfFeatures.History(
            onHistory = inFeaturesOnHistory(from.onHistory(inFeaturesInputHistoryOnHistory)),
        )
        FlatInFeaturesInputVariant.Profile -> InputOfFeatures.Profile(
            onProfile = inFeaturesOnProfile(from.onProfile(inFeaturesInputProfileOnProfile)),
        )
        FlatInFeaturesInputVariant.Reach -> InputOfFeatures.Reach(
            onReach = inFeaturesOnReach(from.onReach(inFeaturesInputReachOnReach)),
        )
        FlatInFeaturesInputVariant.Hiring -> InputOfFeatures.Hiring(
            onHiring = inFeaturesOnHiring(from.onHiring(inFeaturesInputHiringOnHiring)),
        )
        FlatInFeaturesInputVariant.Setup -> InputOfFeatures.Setup(
            onSetup = inFeaturesOnSetup(from.onSetup(inFeaturesInputSetupOnSetup)),
        )
        FlatInFeaturesInputVariant.Journey -> InputOfFeatures.Journey(
            onJourney = inFeaturesOnJourney(from.onJourney(inFeaturesInputJourneyOnJourney)),
        )
        FlatInFeaturesInputVariant.Automations -> InputOfFeatures.Automations(
            onAutomations = inFeaturesOnAutomations(from.onAutomations(inFeaturesInputAutomationsOnAutomations)),
        )
        FlatInFeaturesInputVariant.Project -> InputOfFeatures.Project(
            onProject = inFeaturesOnProject(from.onProject(inFeaturesInputProjectOnProject)),
        )
        FlatInFeaturesInputVariant.Makeup -> InputOfFeatures.Makeup(
            onMakeup = inFeaturesOnMakeup(from.onMakeup(inFeaturesInputMakeupOnMakeup)),
        )
        FlatInFeaturesInputVariant.MakeupPreview -> InputOfFeatures.MakeupPreview(
            onMakeupPreview = inFeaturesOnMakeupPreview(from.onMakeupPreview(inFeaturesInputMakeupPreviewOnMakeupPreview)),
        )
        FlatInFeaturesInputVariant.Context -> InputOfFeatures.Context(onContext = inFeaturesOnContext(from.onContext()))
        FlatInFeaturesInputVariant.Notices -> InputOfFeatures.Notices(
            does = all.notices.inNoticesDoes(from.does(inFeaturesInputNoticesDoes)),
        )
        FlatInFeaturesInputVariant.Quotas -> InputOfFeatures.Quotas(
            onQuotas = inFeaturesOnQuotas(from.onQuotas(inFeaturesInputQuotasOnQuotas)),
        )
        FlatInFeaturesInputVariant.Panel -> InputOfFeatures.Panel(
            onPanel = all.panel.inPanelOnPanel(from.onPanel(inFeaturesInputPanelOnPanel)),
        )
        FlatInFeaturesInputVariant.Catalog -> InputOfFeatures.Catalog(
            onCatalog = inFeaturesOnCatalog(from.onCatalog(inFeaturesInputCatalogOnCatalog)),
        )
        FlatInFeaturesInputVariant.Connections -> InputOfFeatures.Connections(
            onConnections = inFeaturesOnConnections(from.onConnections(inFeaturesInputConnectionsOnConnections)),
        )
        FlatInFeaturesInputVariant.Recovery -> InputOfFeatures.Recovery(
            onRecovery = inFeaturesOnRecovery(from.onRecovery(inFeaturesInputRecoveryOnRecovery)),
        )
        FlatInFeaturesInputVariant.Threads -> InputOfFeatures.Threads(
            onThread = all.threads.inThreadsOnThread(from.onThread(inFeaturesInputThreadsOnThread)),
        )
        FlatInFeaturesInputVariant.Artifacts -> InputOfFeatures.Artifacts(
            onArtifacts = inFeaturesOnArtifacts(from.onArtifacts(inFeaturesInputArtifactsOnArtifacts)),
        )
        FlatInFeaturesInputVariant.Members -> InputOfFeatures.Members(did = all.members.inMembersDid(from.did(inFeaturesInputMembersDid)))
        FlatInFeaturesInputVariant.Worker -> InputOfFeatures.Worker(
            onWorker = inFeaturesOnWorker(from.onWorker(inFeaturesInputWorkerOnWorker)),
        )
        FlatInFeaturesInputVariant.Restore -> InputOfFeatures.Restore(
            onRestore = inFeaturesOnRestore(from.onRestore(inFeaturesInputRestoreOnRestore)),
        )
        FlatInFeaturesInputVariant.ComputerDevices -> InputOfFeatures.ComputerDevices(
            onComputerDevices = inFeaturesOnComputerDevices(from.onComputerDevices(inFeaturesInputComputerDevicesOnComputerDevices)),
        )
        FlatInFeaturesInputVariant.Mail -> InputOfFeatures.Mail(
            onMail = all.mail.inMailOnMail(from.onMail(inFeaturesInputMailOnMail)),
        )
        FlatInFeaturesInputVariant.AllComputers -> InputOfFeatures.AllComputers(
            onAllComputers = inFeaturesOnAllComputers(from.onAllComputers(inFeaturesInputAllComputersOnAllComputers)),
        )
        else -> throw BadBytes("InputOfFeatures $variant")
    }

    fun inFeaturesOnPrograms(from: FlatInFeaturesOnPrograms): OnProgramsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnProgramsVariant.Refused -> OnProgramsOfFeatures.Refused(
            refusedMessage = inFeaturesRefusedMessage(from.refusedMessage(inFeaturesOnProgramsRefusedRefusedMessage)),
        )
        FlatInFeaturesOnProgramsVariant.CardGone -> OnProgramsOfFeatures.CardGone(card = CardIdOfPrograms(from.card()))
        FlatInFeaturesOnProgramsVariant.InSight -> OnProgramsOfFeatures.InSight(
            list = list(from.listLength()) { all.programs.inProgramsShown(from.list(inFeaturesOnProgramsInSightList, it)) },
        )
        FlatInFeaturesOnProgramsVariant.LookAgain -> OnProgramsOfFeatures.LookAgain
        FlatInFeaturesOnProgramsVariant.OpenSheet -> OnProgramsOfFeatures.OpenSheet(
            computer = ComputerKey(from.computer()),
            program = all.programs.inProgramsProgram(from.program(inFeaturesOnProgramsOpenSheetProgram)),
        )
        FlatInFeaturesOnProgramsVariant.Press -> OnProgramsOfFeatures.Press(
            page = PageIdOfPrograms(from.page()),
            button = all.programs.inProgramsButton(from.button()),
        )
        else -> throw BadBytes("OnProgramsOfFeatures $variant")
    }

    fun inFeaturesOnRun(from: FlatInFeaturesOnRun): OnRunOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnRunVariant.Finger -> OnRunOfFeatures.Finger(on = from.on())
        FlatInFeaturesOnRunVariant.TextSize -> OnRunOfFeatures.TextSize(percent = from.percent())
        else -> throw BadBytes("OnRunOfFeatures $variant")
    }

    fun inFeaturesOnBudgets(from: FlatInFeaturesOnBudgets): OnBudgetsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnBudgetsVariant.Read -> OnBudgetsOfFeatures.Read
        FlatInFeaturesOnBudgetsVariant.Unfold -> OnBudgetsOfFeatures.Unfold(
            shortList = all.budgets.inBudgetsShortList(from.shortList()),
            on = from.on(),
        )
        FlatInFeaturesOnBudgetsVariant.CheckFonso -> OnBudgetsOfFeatures.CheckFonso(fonso = from.fonso()?.let { FonsoId(it) })
        FlatInFeaturesOnBudgetsVariant.CheckProject -> OnBudgetsOfFeatures.CheckProject(project = from.project())
        FlatInFeaturesOnBudgetsVariant.OpenApproval -> OnBudgetsOfFeatures.OpenApproval(computer = ComputerKey(from.computer()), approval = from.approval())
        FlatInFeaturesOnBudgetsVariant.OpenSignIn -> OnBudgetsOfFeatures.OpenSignIn(computer = ComputerKey(from.computer()), id = from.id())
        else -> throw BadBytes("OnBudgetsOfFeatures $variant")
    }

    fun inFeaturesOnSignIns(from: FlatInFeaturesOnSignIns): OnSignInsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnSignInsVariant.Read -> OnSignInsOfFeatures.Read
        FlatInFeaturesOnSignInsVariant.RetryVault -> OnSignInsOfFeatures.RetryVault(computer = ComputerKey(from.computer()))
        FlatInFeaturesOnSignInsVariant.Search -> OnSignInsOfFeatures.Search(text = from.text())
        FlatInFeaturesOnSignInsVariant.Goes -> OnSignInsOfFeatures.Goes(
            signInsAt = inFeaturesSignInsAt(from.signInsAt(inFeaturesOnSignInsGoesSignInsAt)),
        )
        FlatInFeaturesOnSignInsVariant.Does -> OnSignInsOfFeatures.Does(
            seen = all.signins.inSigninsSeen(from.seen(inFeaturesOnSignInsDoesSeen)),
            action = all.signins.inSigninsAction(from.action(inFeaturesOnSignInsDoesAction)),
        )
        FlatInFeaturesOnSignInsVariant.OpenPlans -> OnSignInsOfFeatures.OpenPlans(
            seen = all.signins.inSigninsSeen(from.seen(inFeaturesOnSignInsOpenPlansSeen)),
        )
        FlatInFeaturesOnSignInsVariant.OpenCost -> OnSignInsOfFeatures.OpenCost(
            seen = all.signins.inSigninsSeen(from.seen(inFeaturesOnSignInsOpenCostSeen)),
        )
        FlatInFeaturesOnSignInsVariant.OpenVersions -> OnSignInsOfFeatures.OpenVersions(
            seen = all.signins.inSigninsSeen(from.seen(inFeaturesOnSignInsOpenVersionsSeen)),
        )
        FlatInFeaturesOnSignInsVariant.CloseSheet -> OnSignInsOfFeatures.CloseSheet
        FlatInFeaturesOnSignInsVariant.ChoosePlan -> OnSignInsOfFeatures.ChoosePlan(sheet = SheetIdOfSignins(from.sheet()), plan = from.plan())
        FlatInFeaturesOnSignInsVariant.ChooseCost -> OnSignInsOfFeatures.ChooseCost(
            sheet = SheetIdOfSignins(from.sheet()),
            cost = all.signins.inSigninsCost(from.cost()),
        )
        FlatInFeaturesOnSignInsVariant.ChooseVersion -> OnSignInsOfFeatures.ChooseVersion(sheet = SheetIdOfSignins(from.sheet()), version = from.version())
        FlatInFeaturesOnSignInsVariant.OpenService -> OnSignInsOfFeatures.OpenService(
            key = all.connections.inConnectionsConnectionKey(from.key(inFeaturesOnSignInsOpenServiceKey)),
            seen = SeenOfConnections(bytes(from.openServiceSeenAsByteBuffer())),
        )
        else -> throw BadBytes("OnSignInsOfFeatures $variant")
    }

    fun inFeaturesOnSecrets(from: FlatInFeaturesOnSecrets): OnSecretsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnSecretsVariant.Read -> OnSecretsOfFeatures.Read
        FlatInFeaturesOnSecretsVariant.RetryVault -> OnSecretsOfFeatures.RetryVault(computer = ComputerKey(from.computer()))
        FlatInFeaturesOnSecretsVariant.Search -> OnSecretsOfFeatures.Search(text = from.text())
        FlatInFeaturesOnSecretsVariant.PutAway -> OnSecretsOfFeatures.PutAway(number = from.number())
        FlatInFeaturesOnSecretsVariant.Revoke -> OnSecretsOfFeatures.Revoke(
            row = all.secrets.inSecretsRowKey(from.row(inFeaturesOnSecretsRevokeRow)),
        )
        FlatInFeaturesOnSecretsVariant.RevokeReported -> OnSecretsOfFeatures.RevokeReported(
            report = all.secrets.inSecretsReportKey(from.report(inFeaturesOnSecretsRevokeReportedReport)),
        )
        FlatInFeaturesOnSecretsVariant.Delete -> OnSecretsOfFeatures.Delete(
            card = all.secrets.inSecretsCardKey(from.card(inFeaturesOnSecretsDeleteCard)),
        )
        FlatInFeaturesOnSecretsVariant.DeleteElsewhere -> OnSecretsOfFeatures.DeleteElsewhere(
            key = all.secrets.inSecretsElsewhereKey(from.key(inFeaturesOnSecretsDeleteElsewhereKey)),
        )
        FlatInFeaturesOnSecretsVariant.Keep -> OnSecretsOfFeatures.Keep(
            card = all.secrets.inSecretsCardKey(from.card(inFeaturesOnSecretsKeepCard)),
        )
        FlatInFeaturesOnSecretsVariant.KeepOn -> OnSecretsOfFeatures.KeepOn(
            card = all.secrets.inSecretsCardKey(from.card(inFeaturesOnSecretsKeepOnCard)),
            computer = ComputerKey(from.computer()),
        )
        FlatInFeaturesOnSecretsVariant.Pick -> OnSecretsOfFeatures.Pick(
            sheet = SheetIdOfSecrets(from.sheet()),
            computer = ComputerKey(from.computer()),
        )
        FlatInFeaturesOnSecretsVariant.KeepPicked -> OnSecretsOfFeatures.KeepPicked(
            sheet = SheetIdOfSecrets(from.sheet()),
            computer = ComputerKey(from.computer()),
        )
        FlatInFeaturesOnSecretsVariant.Share -> OnSecretsOfFeatures.Share(
            card = all.secrets.inSecretsCardKey(from.card(inFeaturesOnSecretsShareCard)),
        )
        FlatInFeaturesOnSecretsVariant.Edit -> OnSecretsOfFeatures.Edit(
            card = all.secrets.inSecretsCardKey(from.card(inFeaturesOnSecretsEditCard)),
        )
        FlatInFeaturesOnSecretsVariant.OnEdit -> OnSecretsOfFeatures.OnEdit(
            seenEdit = all.secrets.inSecretsSeenEdit(from.seenEdit(inFeaturesOnSecretsOnEditSeenEdit)),
            onEdit = all.secrets.inSecretsOnEdit(from.onEdit(inFeaturesOnSecretsOnEditOnEdit)),
        )
        FlatInFeaturesOnSecretsVariant.Add -> OnSecretsOfFeatures.Add
        FlatInFeaturesOnSecretsVariant.Confirm -> OnSecretsOfFeatures.Confirm(sheet = SheetIdOfSecrets(from.sheet()))
        FlatInFeaturesOnSecretsVariant.Dismiss -> OnSecretsOfFeatures.Dismiss(sheet = SheetIdOfSecrets(from.sheet()))
        FlatInFeaturesOnSecretsVariant.Edits -> OnSecretsOfFeatures.Edits(
            sheet = SheetIdOfSecrets(from.sheet()),
            edit = all.secrets.inSecretsEdit(from.edit(inFeaturesOnSecretsEditsEdit)),
        )
        FlatInFeaturesOnSecretsVariant.Types -> OnSecretsOfFeatures.Types(
            sheet = SheetIdOfSecrets(from.sheet()),
            field = all.secrets.inSecretsField(from.field(inFeaturesOnSecretsTypesField)),
            typed = TypedSecret(bytes(from.typedAsByteBuffer())),
        )
        FlatInFeaturesOnSecretsVariant.Save -> OnSecretsOfFeatures.Save(sheet = SheetIdOfSecrets(from.sheet()))
        FlatInFeaturesOnSecretsVariant.TryAgain -> OnSecretsOfFeatures.TryAgain(saving = SavingIdOfSecrets(from.saving()))
        FlatInFeaturesOnSecretsVariant.StartOver -> OnSecretsOfFeatures.StartOver(saving = SavingIdOfSecrets(from.saving()))
        FlatInFeaturesOnSecretsVariant.AskAgain -> OnSecretsOfFeatures.AskAgain(sheet = SheetIdOfSecrets(from.sheet()))
        FlatInFeaturesOnSecretsVariant.GetKey -> OnSecretsOfFeatures.GetKey(sheet = SheetIdOfSecrets(from.sheet()))
        else -> throw BadBytes("OnSecretsOfFeatures $variant")
    }

    fun inFeaturesOnShells(from: FlatInFeaturesOnShells): OnShellsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnShellsVariant.InFront -> OnShellsOfFeatures.InFront(on = from.on())
        FlatInFeaturesOnShellsVariant.Choose -> OnShellsOfFeatures.Choose(choice = all.shells.inShellsChoice(from.choice()))
        FlatInFeaturesOnShellsVariant.Open -> OnShellsOfFeatures.Open(command = from.command())
        FlatInFeaturesOnShellsVariant.Close -> OnShellsOfFeatures.Close
        FlatInFeaturesOnShellsVariant.Stop -> OnShellsOfFeatures.Stop
        FlatInFeaturesOnShellsVariant.LookAt -> OnShellsOfFeatures.LookAt(part = inFeaturesPart(from.part(inFeaturesOnShellsLookAtPart)))
        FlatInFeaturesOnShellsVariant.Copy -> OnShellsOfFeatures.Copy
        FlatInFeaturesOnShellsVariant.Share -> OnShellsOfFeatures.Share
        else -> throw BadBytes("OnShellsOfFeatures $variant")
    }

    fun inFeaturesOnVerify(from: FlatInFeaturesOnVerify): OnVerifyOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnVerifyVariant.Touch -> OnVerifyOfFeatures.Touch(
            sheet = SheetIdOfVerify(from.sheet()),
            touch = all.verify.inVerifyTouch(from.touch()),
        )
        FlatInFeaturesOnVerifyVariant.WasRead -> OnVerifyOfFeatures.WasRead(sheet = SheetIdOfVerify(from.sheet()))
        else -> throw BadBytes("OnVerifyOfFeatures $variant")
    }

    fun inFeaturesOnFolders(from: FlatInFeaturesOnFolders): OnFoldersOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnFoldersVariant.Look -> OnFoldersOfFeatures.Look
        FlatInFeaturesOnFoldersVariant.Press -> OnFoldersOfFeatures.Press(row = RowKeyOfFolders(from.row()))
        FlatInFeaturesOnFoldersVariant.Approve -> OnFoldersOfFeatures.Approve(sheet = SheetIdOfFolders(from.sheet()))
        FlatInFeaturesOnFoldersVariant.Dismiss -> OnFoldersOfFeatures.Dismiss
        else -> throw BadBytes("OnFoldersOfFeatures $variant")
    }

    fun inFeaturesOnHistory(from: FlatInFeaturesOnHistory): OnHistoryOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnHistoryVariant.Refresh -> OnHistoryOfFeatures.Refresh
        FlatInFeaturesOnHistoryVariant.More -> OnHistoryOfFeatures.More
        FlatInFeaturesOnHistoryVariant.ChooseBy -> OnHistoryOfFeatures.ChooseBy(whose = all.history.inHistoryWhose(from.whose()))
        FlatInFeaturesOnHistoryVariant.ChooseFonso -> OnHistoryOfFeatures.ChooseFonso(fonso = from.fonso()?.let { FonsoId(it) })
        FlatInFeaturesOnHistoryVariant.ShowAll -> OnHistoryOfFeatures.ShowAll
        FlatInFeaturesOnHistoryVariant.Open -> OnHistoryOfFeatures.Open(row = RowKeyOfPermissions(from.row()))
        FlatInFeaturesOnHistoryVariant.Close -> OnHistoryOfFeatures.Close
        FlatInFeaturesOnHistoryVariant.PressDelete -> OnHistoryOfFeatures.PressDelete(computer = ComputerKey(from.computer()))
        FlatInFeaturesOnHistoryVariant.Delete -> OnHistoryOfFeatures.Delete(question = QuestionIdOfHistory(from.question()))
        FlatInFeaturesOnHistoryVariant.Dismiss -> OnHistoryOfFeatures.Dismiss
        FlatInFeaturesOnHistoryVariant.PutAway -> OnHistoryOfFeatures.PutAway(computer = ComputerKey(from.computer()))
        else -> throw BadBytes("OnHistoryOfFeatures $variant")
    }

    fun inFeaturesOnProfile(from: FlatInFeaturesOnProfile): OnProfileOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnProfileVariant.ShowsKnown -> OnProfileOfFeatures.ShowsKnown(on = from.on())
        FlatInFeaturesOnProfileVariant.Save -> OnProfileOfFeatures.Save(
            change = all.profile.inProfileChange(from.change(inFeaturesOnProfileSaveChange)),
        )
        else -> throw BadBytes("OnProfileOfFeatures $variant")
    }

    fun inFeaturesOnReach(from: FlatInFeaturesOnReach): OnReachOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnReachVariant.GoTo -> OnReachOfFeatures.GoTo(
            reachAt = inFeaturesReachAt(from.reachAt(inFeaturesOnReachGoToReachAt)),
        )
        FlatInFeaturesOnReachVariant.Look -> OnReachOfFeatures.Look
        else -> throw BadBytes("OnReachOfFeatures $variant")
    }

    fun inFeaturesOnHiring(from: FlatInFeaturesOnHiring): OnHiringOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnHiringVariant.Look -> OnHiringOfFeatures.Look(
            picker = if (from.hasPicker()) inFeaturesPicker(from.picker()) else null,
        )
        FlatInFeaturesOnHiringVariant.Search -> OnHiringOfFeatures.Search(text = from.text())
        FlatInFeaturesOnHiringVariant.Project -> OnHiringOfFeatures.Project(id = from.id())
        FlatInFeaturesOnHiringVariant.Workspace -> OnHiringOfFeatures.Workspace(id = from.workspaceId())
        FlatInFeaturesOnHiringVariant.WorkspaceHead -> OnHiringOfFeatures.WorkspaceHead(id = from.id())
        FlatInFeaturesOnHiringVariant.Make -> OnHiringOfFeatures.Make(
            value = inFeaturesPlaceToMake(from.value(inFeaturesOnHiringMakeValue)),
        )
        FlatInFeaturesOnHiringVariant.Computer -> OnHiringOfFeatures.Computer(key = ComputerKey(from.key()))
        FlatInFeaturesOnHiringVariant.Typed -> OnHiringOfFeatures.Typed(
            field = all.hiring.inHiringField(from.field()),
            number = from.number(),
            text = WordsOfHiring(from.text()),
        )
        FlatInFeaturesOnHiringVariant.Persona -> OnHiringOfFeatures.Persona(id = from.id())
        FlatInFeaturesOnHiringVariant.ProposedPersona -> OnHiringOfFeatures.ProposedPersona
        FlatInFeaturesOnHiringVariant.ReportsTo -> OnHiringOfFeatures.ReportsTo(fonso = from.fonso()?.let { FonsoId(it) })
        FlatInFeaturesOnHiringVariant.Runner -> OnHiringOfFeatures.Runner(id = from.id())
        FlatInFeaturesOnHiringVariant.Model -> OnHiringOfFeatures.Model(provider = from.provider(), model = from.model())
        FlatInFeaturesOnHiringVariant.Another -> OnHiringOfFeatures.Another
        FlatInFeaturesOnHiringVariant.Looks -> OnHiringOfFeatures.Looks(open = from.open())
        FlatInFeaturesOnHiringVariant.Kind -> OnHiringOfFeatures.Kind(kind = from.kind())
        FlatInFeaturesOnHiringVariant.Hire -> OnHiringOfFeatures.Hire(page = from.page())
        FlatInFeaturesOnHiringVariant.TryAgain -> OnHiringOfFeatures.TryAgain
        FlatInFeaturesOnHiringVariant.Back -> OnHiringOfFeatures.Back
        FlatInFeaturesOnHiringVariant.Seen -> OnHiringOfFeatures.Seen
        FlatInFeaturesOnHiringVariant.TryAgainOf -> OnHiringOfFeatures.TryAgainOf(key = from.key())
        FlatInFeaturesOnHiringVariant.SeenOf -> OnHiringOfFeatures.SeenOf(key = from.key())
        else -> throw BadBytes("OnHiringOfFeatures $variant")
    }

    fun inFeaturesOnSetup(from: FlatInFeaturesOnSetup): OnSetupOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnSetupVariant.Turn -> OnSetupOfFeatures.Turn(place = all.setup.inSetupPlace(from.place()))
        FlatInFeaturesOnSetupVariant.Zone -> OnSetupOfFeatures.Zone(zone = all.setup.inSetupZone(from.zone(inFeaturesOnSetupZoneZone)))
        FlatInFeaturesOnSetupVariant.ReadAnew -> OnSetupOfFeatures.ReadAnew
        FlatInFeaturesOnSetupVariant.OpenPlan -> OnSetupOfFeatures.OpenPlan
        FlatInFeaturesOnSetupVariant.ClosePlan -> OnSetupOfFeatures.ClosePlan
        FlatInFeaturesOnSetupVariant.Apply -> OnSetupOfFeatures.Apply(
            generation = from.generation(),
            button = all.setup.inSetupApplyButton(from.button()),
        )
        FlatInFeaturesOnSetupVariant.OpenMove -> OnSetupOfFeatures.OpenMove
        FlatInFeaturesOnSetupVariant.CloseMove -> OnSetupOfFeatures.CloseMove
        FlatInFeaturesOnSetupVariant.ChooseHarness -> OnSetupOfFeatures.ChooseHarness(harness = from.harness())
        FlatInFeaturesOnSetupVariant.ChooseModel -> OnSetupOfFeatures.ChooseModel(
            model = all.setup.inSetupModel(from.model(inFeaturesOnSetupChooseModelModel)),
        )
        FlatInFeaturesOnSetupVariant.BackInMove -> OnSetupOfFeatures.BackInMove
        FlatInFeaturesOnSetupVariant.NoticeShown -> OnSetupOfFeatures.NoticeShown(question = QuestionIdOfSetup(from.question()))
        FlatInFeaturesOnSetupVariant.Confirm -> OnSetupOfFeatures.Confirm(question = QuestionIdOfSetup(from.question()))
        FlatInFeaturesOnSetupVariant.TryAgain -> OnSetupOfFeatures.TryAgain(switch = from.switchIt())
        FlatInFeaturesOnSetupVariant.StopMove -> OnSetupOfFeatures.StopMove(switch = from.switchIt())
        FlatInFeaturesOnSetupVariant.Quieten -> OnSetupOfFeatures.Quieten(
            quietKind = all.setup.inSetupQuietKind(from.quietKind()),
            until = all.setup.inSetupUntil(from.until()),
        )
        FlatInFeaturesOnSetupVariant.EndQuiet -> OnSetupOfFeatures.EndQuiet(quietKind = all.setup.inSetupQuietKind(from.quietKind()))
        else -> throw BadBytes("OnSetupOfFeatures $variant")
    }

    fun inFeaturesOnJourney(from: FlatInFeaturesOnJourney): OnJourneyOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnJourneyVariant.InFront -> OnJourneyOfFeatures.InFront(on = from.on())
        FlatInFeaturesOnJourneyVariant.OpenSheet -> OnJourneyOfFeatures.OpenSheet
        FlatInFeaturesOnJourneyVariant.CloseSheet -> OnJourneyOfFeatures.CloseSheet
        FlatInFeaturesOnJourneyVariant.ReadAgain -> OnJourneyOfFeatures.ReadAgain
        FlatInFeaturesOnJourneyVariant.Pick -> OnJourneyOfFeatures.Pick(member = from.member())
        FlatInFeaturesOnJourneyVariant.Start -> OnJourneyOfFeatures.Start(stamp = StampOfJourney(from.stamp()))
        FlatInFeaturesOnJourneyVariant.Stop -> OnJourneyOfFeatures.Stop(cut = from.cut())
        else -> throw BadBytes("OnJourneyOfFeatures $variant")
    }

    fun inFeaturesOnAutomations(from: FlatInFeaturesOnAutomations): OnAutomationsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnAutomationsVariant.Review -> OnAutomationsOfFeatures.Review(
            computer = ComputerKey(from.computer()),
            seen = from.seen(),
            action = inFeaturesReviewAction(from.action()),
        )
        FlatInFeaturesOnAutomationsVariant.Look -> OnAutomationsOfFeatures.Look(
            view = all.automations.inAutomationsView(from.view(inFeaturesOnAutomationsLookView)),
        )
        FlatInFeaturesOnAutomationsVariant.MoreRemoved -> OnAutomationsOfFeatures.MoreRemoved(computer = ComputerKey(from.computer()))
        FlatInFeaturesOnAutomationsVariant.OpenSheet -> OnAutomationsOfFeatures.OpenSheet(
            automation = all.automations.inAutomationsAutomationKey(from.automation(inFeaturesOnAutomationsOpenSheetAutomation)),
        )
        FlatInFeaturesOnAutomationsVariant.CloseSheet -> OnAutomationsOfFeatures.CloseSheet
        FlatInFeaturesOnAutomationsVariant.ReadAgain -> OnAutomationsOfFeatures.ReadAgain
        FlatInFeaturesOnAutomationsVariant.Press -> OnAutomationsOfFeatures.Press(
            automation = all.automations.inAutomationsAutomationKey(from.automation(inFeaturesOnAutomationsPressAutomation)),
            action = all.automations.inAutomationsAction(from.pressAction()),
        )
        FlatInFeaturesOnAutomationsVariant.Confirm -> OnAutomationsOfFeatures.Confirm(question = QuestionIdOfAutomations(from.question()))
        FlatInFeaturesOnAutomationsVariant.Dismiss -> OnAutomationsOfFeatures.Dismiss
        else -> throw BadBytes("OnAutomationsOfFeatures $variant")
    }

    fun inFeaturesOnProject(from: FlatInFeaturesOnProject): OnProjectOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnProjectVariant.Choose -> OnProjectOfFeatures.Choose(
            subject = all.project.inProjectSubject(from.subject(inFeaturesOnProjectChooseSubject)),
        )
        FlatInFeaturesOnProjectVariant.Confirm -> OnProjectOfFeatures.Confirm(question = QuestionIdOfProject(from.question()))
        FlatInFeaturesOnProjectVariant.Dismiss -> OnProjectOfFeatures.Dismiss
        FlatInFeaturesOnProjectVariant.CheckStatus -> OnProjectOfFeatures.CheckStatus
        else -> throw BadBytes("OnProjectOfFeatures $variant")
    }

    fun inFeaturesOnMakeup(from: FlatInFeaturesOnMakeup): OnMakeupOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnMakeupVariant.Opens -> OnMakeupOfFeatures.Opens(tab = all.makeup.inMakeupTab(from.tab()))
        FlatInFeaturesOnMakeupVariant.Leaves -> OnMakeupOfFeatures.Leaves
        FlatInFeaturesOnMakeupVariant.Shows -> OnMakeupOfFeatures.Shows(tab = all.makeup.inMakeupTab(from.tab()))
        FlatInFeaturesOnMakeupVariant.OpensTool -> OnMakeupOfFeatures.OpensTool(tag = from.tag())
        FlatInFeaturesOnMakeupVariant.Changes -> OnMakeupOfFeatures.Changes(tap = all.makeup.inMakeupTap(from.tap(inFeaturesOnMakeupChangesTap)))
        FlatInFeaturesOnMakeupVariant.OpensAbility -> OnMakeupOfFeatures.OpensAbility(id = from.id(), isOpen = from.isOpen())
        FlatInFeaturesOnMakeupVariant.Searches -> OnMakeupOfFeatures.Searches(
            ability = from.ability(),
            section = from.section(),
            text = from.text(),
        )
        FlatInFeaturesOnMakeupVariant.Save -> OnMakeupOfFeatures.Save
        FlatInFeaturesOnMakeupVariant.Signs -> OnMakeupOfFeatures.Signs(question = QuestionIdOfPermissions(from.question()))
        FlatInFeaturesOnMakeupVariant.ClosesSheet -> OnMakeupOfFeatures.ClosesSheet(question = QuestionIdOfPermissions(from.question()))
        FlatInFeaturesOnMakeupVariant.Discard -> OnMakeupOfFeatures.Discard
        else -> throw BadBytes("OnMakeupOfFeatures $variant")
    }

    fun inFeaturesOnMakeupPreview(from: FlatInFeaturesOnMakeupPreview): OnMakeupPreviewOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnMakeupPreviewVariant.Shows -> OnMakeupPreviewOfFeatures.Shows(tab = all.makeup.inMakeupPreviewTab(from.tab()))
        FlatInFeaturesOnMakeupPreviewVariant.TryAgain -> OnMakeupPreviewOfFeatures.TryAgain
        else -> throw BadBytes("OnMakeupPreviewOfFeatures $variant")
    }

    fun inFeaturesOnContext(number: Int): OnContextOfFeatures = OnContextOfFeatures.entries[number]

    fun inFeaturesOnQuotas(from: FlatInFeaturesOnQuotas): OnQuotasOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnQuotasVariant.Open -> OnQuotasOfFeatures.Open(
            account = all.quotas.inQuotasAccountKey(from.account(inFeaturesOnQuotasOpenAccount)),
        )
        FlatInFeaturesOnQuotasVariant.Close -> OnQuotasOfFeatures.Close
        FlatInFeaturesOnQuotasVariant.Refresh -> OnQuotasOfFeatures.Refresh
        FlatInFeaturesOnQuotasVariant.Touched -> OnQuotasOfFeatures.Touched(on = from.on())
        FlatInFeaturesOnQuotasVariant.Held -> OnQuotasOfFeatures.Held(
            account = all.quotas.inQuotasAccountKey(from.account(inFeaturesOnQuotasHeldAccount)),
            kind = from.kind(inFeaturesOnQuotasHeldKind)?.let { all.quotas.inQuotasResetKind(it) },
        )
        else -> throw BadBytes("OnQuotasOfFeatures $variant")
    }

    fun inFeaturesOnCatalog(from: FlatInFeaturesOnCatalog): OnCatalogOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnCatalogVariant.Looks -> OnCatalogOfFeatures.Looks(
            view = all.catalog.inCatalogView(from.view(inFeaturesOnCatalogLooksView)),
        )
        FlatInFeaturesOnCatalogVariant.InSight -> OnCatalogOfFeatures.InSight(
            packages = list(from.packagesLength()) { all.catalog.inCatalogPackageId(from.packages(inFeaturesOnCatalogInSightPackages, it)) },
        )
        FlatInFeaturesOnCatalogVariant.TryAgain -> OnCatalogOfFeatures.TryAgain
        FlatInFeaturesOnCatalogVariant.OpenPackage -> OnCatalogOfFeatures.OpenPackage(
            `package` = all.catalog.inCatalogPackageId(from.packageIt(inFeaturesOnCatalogOpenPackagePackageIt)),
        )
        FlatInFeaturesOnCatalogVariant.ClosePackage -> OnCatalogOfFeatures.ClosePackage
        FlatInFeaturesOnCatalogVariant.TapSwitch -> OnCatalogOfFeatures.TapSwitch(seen = SwitchIdOfCatalog(from.seen()), on = from.on())
        FlatInFeaturesOnCatalogVariant.Review -> OnCatalogOfFeatures.Review(
            asked = all.install.inInstallAsked(from.asked(inFeaturesOnCatalogReviewAsked)),
        )
        FlatInFeaturesOnCatalogVariant.CloseSheet -> OnCatalogOfFeatures.CloseSheet
        FlatInFeaturesOnCatalogVariant.Yes -> OnCatalogOfFeatures.Yes(drawn = inFeaturesDrawn(from.drawn(inFeaturesOnCatalogYesDrawn)))
        FlatInFeaturesOnCatalogVariant.Choose -> OnCatalogOfFeatures.Choose(
            version = VersionOfInstall(from.version()),
            list = from.list(),
            choice = from.choice(),
            on = from.on(),
        )
        FlatInFeaturesOnCatalogVariant.TickAccess -> OnCatalogOfFeatures.TickAccess(
            version = VersionOfInstall(from.version()),
            `package` = from.tickAccessPackageIt(),
            on = from.on(),
        )
        FlatInFeaturesOnCatalogVariant.RowsWereRead -> OnCatalogOfFeatures.RowsWereRead(rows = RowsIdOfApproval(from.rows()))
        FlatInFeaturesOnCatalogVariant.ReadTicksAgain -> OnCatalogOfFeatures.ReadTicksAgain
        FlatInFeaturesOnCatalogVariant.CheckAgain -> OnCatalogOfFeatures.CheckAgain
        FlatInFeaturesOnCatalogVariant.OpenSource -> OnCatalogOfFeatures.OpenSource(
            version = VersionOfInstall(from.version()),
            `package` = from.openSourcePackageIt(),
        )
        FlatInFeaturesOnCatalogVariant.OpenFiles -> OnCatalogOfFeatures.OpenFiles(
            version = VersionOfInstall(from.version()),
            `package` = from.openFilesPackageIt(),
        )
        FlatInFeaturesOnCatalogVariant.ReadAgain -> OnCatalogOfFeatures.ReadAgain
        FlatInFeaturesOnCatalogVariant.CloseText -> OnCatalogOfFeatures.CloseText
        else -> throw BadBytes("OnCatalogOfFeatures $variant")
    }

    fun inFeaturesDrawn(from: FlatInFeaturesDrawn): DrawnOfFeatures = DrawnOfFeatures(
        version = VersionOfInstall(from.version()),
        choices = ChoicesVersionOfInstall(from.choices()),
        review = from.review(),
        digest = from.digest(),
    )

    fun inFeaturesOnConnections(from: FlatInFeaturesOnConnections): OnConnectionsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnConnectionsVariant.Goes -> OnConnectionsOfFeatures.Goes(
            connectionsAt = inFeaturesConnectionsAt(from.connectionsAt(inFeaturesOnConnectionsGoesConnectionsAt)),
        )
        FlatInFeaturesOnConnectionsVariant.Pull -> OnConnectionsOfFeatures.Pull
        FlatInFeaturesOnConnectionsVariant.Set -> OnConnectionsOfFeatures.Set(
            action = from.action(),
            stamp = StampOfConnections(from.stamp()),
            effect = all.connections.inConnectionsEffect(from.effect()),
        )
        FlatInFeaturesOnConnectionsVariant.RemoveRule -> OnConnectionsOfFeatures.RemoveRule(rule = from.rule(), stamp = StampOfConnections(from.stamp()))
        FlatInFeaturesOnConnectionsVariant.AskForAccess -> OnConnectionsOfFeatures.AskForAccess(on = from.on())
        FlatInFeaturesOnConnectionsVariant.OpenCard -> OnConnectionsOfFeatures.OpenCard(card = from.card())
        FlatInFeaturesOnConnectionsVariant.StartRule -> OnConnectionsOfFeatures.StartRule
        FlatInFeaturesOnConnectionsVariant.Draft -> OnConnectionsOfFeatures.Draft(
            edit = all.connections.inConnectionsEdit(from.edit(inFeaturesOnConnectionsDraftEdit)),
        )
        FlatInFeaturesOnConnectionsVariant.AddRule -> OnConnectionsOfFeatures.AddRule(stamp = StampOfConnections(from.stamp()))
        FlatInFeaturesOnConnectionsVariant.EndRule -> OnConnectionsOfFeatures.EndRule
        FlatInFeaturesOnConnectionsVariant.Signs -> OnConnectionsOfFeatures.Signs(question = QuestionIdOfPermissions(from.question()))
        FlatInFeaturesOnConnectionsVariant.ClosesSheet -> OnConnectionsOfFeatures.ClosesSheet(question = QuestionIdOfPermissions(from.question()))
        FlatInFeaturesOnConnectionsVariant.Choose -> OnConnectionsOfFeatures.Choose(
            tool = all.connections.inConnectionsToolKey(from.tool(inFeaturesOnConnectionsChooseTool)),
            on = from.on(),
        )
        FlatInFeaturesOnConnectionsVariant.Approve -> OnConnectionsOfFeatures.Approve(stamp = StampOfConnections(from.stamp()))
        FlatInFeaturesOnConnectionsVariant.SwitchTool -> OnConnectionsOfFeatures.SwitchTool(
            tool = all.connections.inConnectionsToolKey(from.tool(inFeaturesOnConnectionsSwitchToolTool)),
            on = from.on(),
        )
        FlatInFeaturesOnConnectionsVariant.MoreUses -> OnConnectionsOfFeatures.MoreUses(use = if (from.hasUseIt()) UseIdOfConnections(from.useIt()) else null)
        FlatInFeaturesOnConnectionsVariant.HistoryAnew -> OnConnectionsOfFeatures.HistoryAnew
        FlatInFeaturesOnConnectionsVariant.OpenUse -> OnConnectionsOfFeatures.OpenUse(use = UseIdOfConnections(from.openUseUseIt()))
        FlatInFeaturesOnConnectionsVariant.CloseUse -> OnConnectionsOfFeatures.CloseUse
        else -> throw BadBytes("OnConnectionsOfFeatures $variant")
    }

    fun inFeaturesOnRecovery(from: FlatInFeaturesOnRecovery): OnRecoveryOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnRecoveryVariant.Touch -> OnRecoveryOfFeatures.Touch(
            page = PageIdOfRecovery(from.page()),
            touch = all.recovery.inRecoveryTouch(from.touch()),
        )
        FlatInFeaturesOnRecoveryVariant.Choose -> OnRecoveryOfFeatures.Choose
        FlatInFeaturesOnRecoveryVariant.Back -> OnRecoveryOfFeatures.Back
        else -> throw BadBytes("OnRecoveryOfFeatures $variant")
    }

    fun inFeaturesOnArtifacts(from: FlatInFeaturesOnArtifacts): OnArtifactsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnArtifactsVariant.InFront -> OnArtifactsOfFeatures.InFront(on = from.on())
        FlatInFeaturesOnArtifactsVariant.Older -> OnArtifactsOfFeatures.Older
        FlatInFeaturesOnArtifactsVariant.TryAgain -> OnArtifactsOfFeatures.TryAgain
        else -> throw BadBytes("OnArtifactsOfFeatures $variant")
    }

    fun inFeaturesOnWorker(from: FlatInFeaturesOnWorker): OnWorkerOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnWorkerVariant.Press -> OnWorkerOfFeatures.Press(action = all.worker.inWorkerAction(from.action()), mark = from.mark())
        FlatInFeaturesOnWorkerVariant.Dismiss -> OnWorkerOfFeatures.Dismiss
        FlatInFeaturesOnWorkerVariant.Confirm -> OnWorkerOfFeatures.Confirm(
            mark = from.mark(),
            loss = from.loss(inFeaturesOnWorkerConfirmLoss)?.let { all.worker.inWorkerLoss(it) },
        )
        else -> throw BadBytes("OnWorkerOfFeatures $variant")
    }

    fun inFeaturesOnRestore(from: FlatInFeaturesOnRestore): OnRestoreOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnRestoreVariant.SetDone -> OnRestoreOfFeatures.SetDone(run = from.run(), id = from.id(), done = from.done())
        else -> throw BadBytes("OnRestoreOfFeatures $variant")
    }

    fun inFeaturesOnComputerDevices(from: FlatInFeaturesOnComputerDevices): OnComputerDevicesOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnComputerDevicesVariant.Save -> OnComputerDevicesOfFeatures.Save(handle = from.handle(), name = from.name())
        FlatInFeaturesOnComputerDevicesVariant.Unpair -> OnComputerDevicesOfFeatures.Unpair(handle = from.handle())
        FlatInFeaturesOnComputerDevicesVariant.Confirm -> OnComputerDevicesOfFeatures.Confirm(handle = from.handle())
        FlatInFeaturesOnComputerDevicesVariant.Cancel -> OnComputerDevicesOfFeatures.Cancel(handle = from.handle())
        FlatInFeaturesOnComputerDevicesVariant.PairThem -> OnComputerDevicesOfFeatures.PairThem(handle = from.handle())
        FlatInFeaturesOnComputerDevicesVariant.Refresh -> OnComputerDevicesOfFeatures.Refresh
        FlatInFeaturesOnComputerDevicesVariant.Visible -> OnComputerDevicesOfFeatures.Visible(visible = from.visible())
        FlatInFeaturesOnComputerDevicesVariant.AskAgain -> OnComputerDevicesOfFeatures.AskAgain
        else -> throw BadBytes("OnComputerDevicesOfFeatures $variant")
    }

    fun inFeaturesOnAllComputers(from: FlatInFeaturesOnAllComputers): OnAllComputersOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesOnAllComputersVariant.Comes -> OnAllComputersOfFeatures.Comes(
            at = all.computers.inComputersAt(from.at(inFeaturesOnAllComputersComesAt)),
        )
        FlatInFeaturesOnAllComputersVariant.Leaves -> OnAllComputersOfFeatures.Leaves(
            at = all.computers.inComputersAt(from.at(inFeaturesOnAllComputersLeavesAt)),
        )
        FlatInFeaturesOnAllComputersVariant.Refresh -> OnAllComputersOfFeatures.Refresh
        FlatInFeaturesOnAllComputersVariant.Unfold -> OnAllComputersOfFeatures.Unfold(part = from.part(), isOpen = from.isOpen())
        else -> throw BadBytes("OnAllComputersOfFeatures $variant")
    }

    private fun pairOfComputerKeyAndInProgramsProgram(from: FlatPairOfComputerKeyAndInProgramsProgram) = Pair(ComputerKey(from.first()), all.programs.inProgramsProgram(from.second(pairOfComputerKeyAndInProgramsProgramSecond)))
}
