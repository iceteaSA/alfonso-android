// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.approval.NotHere as NotHereOfApproval
import io.cortexkit.alfonso.bridge.features.AnswerByline as AnswerBylineOfFeatures
import io.cortexkit.alfonso.bridge.features.AnswerFact as AnswerFactOfFeatures
import io.cortexkit.alfonso.bridge.features.AnswerWords as AnswerWordsOfFeatures
import io.cortexkit.alfonso.bridge.features.ApprovalKeyCard as ApprovalKeyCardOfFeatures
import io.cortexkit.alfonso.bridge.features.AutomationRefusal as AutomationRefusalOfFeatures
import io.cortexkit.alfonso.bridge.features.AutomationsPage as AutomationsPageOfFeatures
import io.cortexkit.alfonso.bridge.features.BudgetsPage as BudgetsPageOfFeatures
import io.cortexkit.alfonso.bridge.features.CardNow as CardNowOfFeatures
import io.cortexkit.alfonso.bridge.features.CardOfMessage as CardOfMessageOfFeatures
import io.cortexkit.alfonso.bridge.features.CardPage as CardPageOfFeatures
import io.cortexkit.alfonso.bridge.features.CatalogPage as CatalogPageOfFeatures
import io.cortexkit.alfonso.bridge.features.CatalogWords as CatalogWordsOfFeatures
import io.cortexkit.alfonso.bridge.features.ComputerDevicesPage as ComputerDevicesPageOfFeatures
import io.cortexkit.alfonso.bridge.features.ComputerOfPlaces as ComputerOfPlacesOfFeatures
import io.cortexkit.alfonso.bridge.features.ComputerToPick as ComputerToPickOfFeatures
import io.cortexkit.alfonso.bridge.features.ConnectionsAt as ConnectionsAtOfFeatures
import io.cortexkit.alfonso.bridge.features.ConnectionsPage as ConnectionsPageOfFeatures
import io.cortexkit.alfonso.bridge.features.ContextOf as ContextOfOfFeatures
import io.cortexkit.alfonso.bridge.features.ContextOn as ContextOnOfFeatures
import io.cortexkit.alfonso.bridge.features.ContextPage as ContextPageOfFeatures
import io.cortexkit.alfonso.bridge.features.ContextShown as ContextShownOfFeatures
import io.cortexkit.alfonso.bridge.features.ContextTab as ContextTabOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesAction as DevicesActionOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesBlocked as DevicesBlockedOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesButton as DevicesButtonOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesConfirmation as DevicesConfirmationOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesLink as DevicesLinkOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesOutcome as DevicesOutcomeOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesPeer as DevicesPeerOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesRename as DevicesRenameOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesResult as DevicesResultOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesRow as DevicesRowOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesSection as DevicesSectionOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesStatus as DevicesStatusOfFeatures
import io.cortexkit.alfonso.bridge.features.FaceOf as FaceOfOfFeatures
import io.cortexkit.alfonso.bridge.features.FilePage as FilePageOfFeatures
import io.cortexkit.alfonso.bridge.features.FolderRowTrouble as FolderRowTroubleOfFeatures
import io.cortexkit.alfonso.bridge.features.FolderRowWords as FolderRowWordsOfFeatures
import io.cortexkit.alfonso.bridge.features.FolderSheetWords as FolderSheetWordsOfFeatures
import io.cortexkit.alfonso.bridge.features.FolderTappedTrouble as FolderTappedTroubleOfFeatures
import io.cortexkit.alfonso.bridge.features.FoldersPage as FoldersPageOfFeatures
import io.cortexkit.alfonso.bridge.features.FoldersWords as FoldersWordsOfFeatures
import io.cortexkit.alfonso.bridge.features.HeldAutomation as HeldAutomationOfFeatures
import io.cortexkit.alfonso.bridge.features.HireOf as HireOfOfFeatures
import io.cortexkit.alfonso.bridge.features.HiringAt as HiringAtOfFeatures
import io.cortexkit.alfonso.bridge.features.HiringPage as HiringPageOfFeatures
import io.cortexkit.alfonso.bridge.features.HistoryLines as HistoryLinesOfFeatures
import io.cortexkit.alfonso.bridge.features.HistoryPage as HistoryPageOfFeatures
import io.cortexkit.alfonso.bridge.features.HistoryQuestionWords as HistoryQuestionWordsOfFeatures
import io.cortexkit.alfonso.bridge.features.HistoryRowWords as HistoryRowWordsOfFeatures
import io.cortexkit.alfonso.bridge.features.HistoryTrouble as HistoryTroubleOfFeatures
import io.cortexkit.alfonso.bridge.features.HistoryWords as HistoryWordsOfFeatures
import io.cortexkit.alfonso.bridge.features.InFilter as InFilterOfFeatures
import io.cortexkit.alfonso.bridge.features.JourneyPage as JourneyPageOfFeatures
import io.cortexkit.alfonso.bridge.features.LastWord as LastWordOfFeatures
import io.cortexkit.alfonso.bridge.features.Lines as LinesOfFeatures
import io.cortexkit.alfonso.bridge.features.LinkedServices as LinkedServicesOfFeatures
import io.cortexkit.alfonso.bridge.features.LookRow as LookRowOfFeatures
import io.cortexkit.alfonso.bridge.features.LooksPage as LooksPageOfFeatures
import io.cortexkit.alfonso.bridge.features.MadeOn as MadeOnOfFeatures
import io.cortexkit.alfonso.bridge.features.MakeupPage as MakeupPageOfFeatures
import io.cortexkit.alfonso.bridge.features.MakeupPreviewPage as MakeupPreviewPageOfFeatures
import io.cortexkit.alfonso.bridge.features.MakeupRefused as MakeupRefusedOfFeatures
import io.cortexkit.alfonso.bridge.features.MakingNow as MakingNowOfFeatures
import io.cortexkit.alfonso.bridge.features.MembersComputer as MembersComputerOfFeatures
import io.cortexkit.alfonso.bridge.features.MembersPage as MembersPageOfFeatures
import io.cortexkit.alfonso.bridge.features.NameOfModel as NameOfModelOfFeatures
import io.cortexkit.alfonso.bridge.features.NeedsOfSignIn as NeedsOfSignInOfFeatures
import io.cortexkit.alfonso.bridge.features.NoticesPage as NoticesPageOfFeatures
import io.cortexkit.alfonso.bridge.features.Open as OpenOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenAccount as OpenAccountOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenAnswer as OpenAnswerOfFeatures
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
import io.cortexkit.alfonso.bridge.features.OpenTool as OpenToolOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenVerify as OpenVerifyOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenWorker as OpenWorkerOfFeatures
import io.cortexkit.alfonso.bridge.features.PackagePage as PackagePageOfFeatures
import io.cortexkit.alfonso.bridge.features.PackagePicture as PackagePictureOfFeatures
import io.cortexkit.alfonso.bridge.features.Page as PageOfFeatures
import io.cortexkit.alfonso.bridge.features.PanelPage as PanelPageOfFeatures
import io.cortexkit.alfonso.bridge.features.Part as PartOfFeatures
import io.cortexkit.alfonso.bridge.features.PickerPage as PickerPageOfFeatures
import io.cortexkit.alfonso.bridge.features.PickerRow as PickerRowOfFeatures
import io.cortexkit.alfonso.bridge.features.PickerSection as PickerSectionOfFeatures
import io.cortexkit.alfonso.bridge.features.Picks as PicksOfFeatures
import io.cortexkit.alfonso.bridge.features.PlaceRows as PlaceRowsOfFeatures
import io.cortexkit.alfonso.bridge.features.PlaceToMake as PlaceToMakeOfFeatures
import io.cortexkit.alfonso.bridge.features.PluginTopic as PluginTopicOfFeatures
import io.cortexkit.alfonso.bridge.features.ProfilePage as ProfilePageOfFeatures
import io.cortexkit.alfonso.bridge.features.ProgramsPage as ProgramsPageOfFeatures
import io.cortexkit.alfonso.bridge.features.ProjectPage as ProjectPageOfFeatures
import io.cortexkit.alfonso.bridge.features.ProjectWords as ProjectWordsOfFeatures
import io.cortexkit.alfonso.bridge.features.ProposalNow as ProposalNowOfFeatures
import io.cortexkit.alfonso.bridge.features.QuotasComputer as QuotasComputerOfFeatures
import io.cortexkit.alfonso.bridge.features.QuotasPage as QuotasPageOfFeatures
import io.cortexkit.alfonso.bridge.features.ReachAt as ReachAtOfFeatures
import io.cortexkit.alfonso.bridge.features.ReachPage as ReachPageOfFeatures
import io.cortexkit.alfonso.bridge.features.RecoveryPage as RecoveryPageOfFeatures
import io.cortexkit.alfonso.bridge.features.RefusedMessage as RefusedMessageOfFeatures
import io.cortexkit.alfonso.bridge.features.RegisterWords as RegisterWordsOfFeatures
import io.cortexkit.alfonso.bridge.features.RestoreCause as RestoreCauseOfFeatures
import io.cortexkit.alfonso.bridge.features.RestoreChecklist as RestoreChecklistOfFeatures
import io.cortexkit.alfonso.bridge.features.RestoreNotice as RestoreNoticeOfFeatures
import io.cortexkit.alfonso.bridge.features.RestorePage as RestorePageOfFeatures
import io.cortexkit.alfonso.bridge.features.RestorePart as RestorePartOfFeatures
import io.cortexkit.alfonso.bridge.features.RestoreProgress as RestoreProgressOfFeatures
import io.cortexkit.alfonso.bridge.features.RestoreRun as RestoreRunOfFeatures
import io.cortexkit.alfonso.bridge.features.RestoreTask as RestoreTaskOfFeatures
import io.cortexkit.alfonso.bridge.features.ReviewButton as ReviewButtonOfFeatures
import io.cortexkit.alfonso.bridge.features.ReviewCard as ReviewCardOfFeatures
import io.cortexkit.alfonso.bridge.features.ReviewDetail as ReviewDetailOfFeatures
import io.cortexkit.alfonso.bridge.features.ReviewLink as ReviewLinkOfFeatures
import io.cortexkit.alfonso.bridge.features.ReviewNotice as ReviewNoticeOfFeatures
import io.cortexkit.alfonso.bridge.features.ReviewPage as ReviewPageOfFeatures
import io.cortexkit.alfonso.bridge.features.ReviewReminder as ReviewReminderOfFeatures
import io.cortexkit.alfonso.bridge.features.RowExplanation as RowExplanationOfFeatures
import io.cortexkit.alfonso.bridge.features.RowWords as RowWordsOfFeatures
import io.cortexkit.alfonso.bridge.features.RunExplanation as RunExplanationOfFeatures
import io.cortexkit.alfonso.bridge.features.RunPage as RunPageOfFeatures
import io.cortexkit.alfonso.bridge.features.RunsOn as RunsOnOfFeatures
import io.cortexkit.alfonso.bridge.features.SecretsFonso as SecretsFonsoOfFeatures
import io.cortexkit.alfonso.bridge.features.SecretsPage as SecretsPageOfFeatures
import io.cortexkit.alfonso.bridge.features.SetupPage as SetupPageOfFeatures
import io.cortexkit.alfonso.bridge.features.SetupRefused as SetupRefusedOfFeatures
import io.cortexkit.alfonso.bridge.features.ShellsPage as ShellsPageOfFeatures
import io.cortexkit.alfonso.bridge.features.SignInsAt as SignInsAtOfFeatures
import io.cortexkit.alfonso.bridge.features.SignInsPage as SignInsPageOfFeatures
import io.cortexkit.alfonso.bridge.features.StartedBy as StartedByOfFeatures
import io.cortexkit.alfonso.bridge.features.StepsPiece as StepsPieceOfFeatures
import io.cortexkit.alfonso.bridge.features.Taken as TakenOfFeatures
import io.cortexkit.alfonso.bridge.features.ThreadsPage as ThreadsPageOfFeatures
import io.cortexkit.alfonso.bridge.features.UnfinishedFile as UnfinishedFileOfFeatures
import io.cortexkit.alfonso.bridge.features.VaultHold as VaultHoldOfFeatures
import io.cortexkit.alfonso.bridge.features.VerifyPage as VerifyPageOfFeatures
import io.cortexkit.alfonso.bridge.features.Whole as WholeOfFeatures
import io.cortexkit.alfonso.bridge.features.Whom as WhomOfFeatures
import io.cortexkit.alfonso.bridge.features.WorkerPage as WorkerPageOfFeatures
import io.cortexkit.alfonso.bridge.flat.InFeaturesAnswerByline as FlatInFeaturesAnswerByline
import io.cortexkit.alfonso.bridge.flat.InFeaturesAnswerBylineVariant as FlatInFeaturesAnswerBylineVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesAnswerFact as FlatInFeaturesAnswerFact
import io.cortexkit.alfonso.bridge.flat.InFeaturesAnswerWords as FlatInFeaturesAnswerWords
import io.cortexkit.alfonso.bridge.flat.InFeaturesApprovalKeyCard as FlatInFeaturesApprovalKeyCard
import io.cortexkit.alfonso.bridge.flat.InFeaturesAutomationRefusal as FlatInFeaturesAutomationRefusal
import io.cortexkit.alfonso.bridge.flat.InFeaturesAutomationsPage as FlatInFeaturesAutomationsPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesBudgetsPage as FlatInFeaturesBudgetsPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesCardNow as FlatInFeaturesCardNow
import io.cortexkit.alfonso.bridge.flat.InFeaturesCardNowVariant as FlatInFeaturesCardNowVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesCardOfMessage as FlatInFeaturesCardOfMessage
import io.cortexkit.alfonso.bridge.flat.InFeaturesCardPage as FlatInFeaturesCardPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesCatalogPage as FlatInFeaturesCatalogPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesCatalogWords as FlatInFeaturesCatalogWords
import io.cortexkit.alfonso.bridge.flat.InFeaturesComputerDevicesPage as FlatInFeaturesComputerDevicesPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesComputerOfPlaces as FlatInFeaturesComputerOfPlaces
import io.cortexkit.alfonso.bridge.flat.InFeaturesComputerToPick as FlatInFeaturesComputerToPick
import io.cortexkit.alfonso.bridge.flat.InFeaturesConnectionsAt as FlatInFeaturesConnectionsAt
import io.cortexkit.alfonso.bridge.flat.InFeaturesConnectionsAtVariant as FlatInFeaturesConnectionsAtVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesConnectionsPage as FlatInFeaturesConnectionsPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesContextOf as FlatInFeaturesContextOf
import io.cortexkit.alfonso.bridge.flat.InFeaturesContextOn as FlatInFeaturesContextOn
import io.cortexkit.alfonso.bridge.flat.InFeaturesContextPage as FlatInFeaturesContextPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesContextShown as FlatInFeaturesContextShown
import io.cortexkit.alfonso.bridge.flat.InFeaturesContextShownVariant as FlatInFeaturesContextShownVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesContextTab as FlatInFeaturesContextTab
import io.cortexkit.alfonso.bridge.flat.InFeaturesDevicesAction as FlatInFeaturesDevicesAction
import io.cortexkit.alfonso.bridge.flat.InFeaturesDevicesActionVariant as FlatInFeaturesDevicesActionVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesDevicesBlocked as FlatInFeaturesDevicesBlocked
import io.cortexkit.alfonso.bridge.flat.InFeaturesDevicesBlockedVariant as FlatInFeaturesDevicesBlockedVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesDevicesButton as FlatInFeaturesDevicesButton
import io.cortexkit.alfonso.bridge.flat.InFeaturesDevicesConfirmation as FlatInFeaturesDevicesConfirmation
import io.cortexkit.alfonso.bridge.flat.InFeaturesDevicesLink as FlatInFeaturesDevicesLink
import io.cortexkit.alfonso.bridge.flat.InFeaturesDevicesOutcome as FlatInFeaturesDevicesOutcome
import io.cortexkit.alfonso.bridge.flat.InFeaturesDevicesPeer as FlatInFeaturesDevicesPeer
import io.cortexkit.alfonso.bridge.flat.InFeaturesDevicesRename as FlatInFeaturesDevicesRename
import io.cortexkit.alfonso.bridge.flat.InFeaturesDevicesResult as FlatInFeaturesDevicesResult
import io.cortexkit.alfonso.bridge.flat.InFeaturesDevicesResultVariant as FlatInFeaturesDevicesResultVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesDevicesRow as FlatInFeaturesDevicesRow
import io.cortexkit.alfonso.bridge.flat.InFeaturesDevicesSection as FlatInFeaturesDevicesSection
import io.cortexkit.alfonso.bridge.flat.InFeaturesDevicesStatus as FlatInFeaturesDevicesStatus
import io.cortexkit.alfonso.bridge.flat.InFeaturesDevicesStatusVariant as FlatInFeaturesDevicesStatusVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesFaceOf as FlatInFeaturesFaceOf
import io.cortexkit.alfonso.bridge.flat.InFeaturesFilePage as FlatInFeaturesFilePage
import io.cortexkit.alfonso.bridge.flat.InFeaturesFolderRowTrouble as FlatInFeaturesFolderRowTrouble
import io.cortexkit.alfonso.bridge.flat.InFeaturesFolderRowWords as FlatInFeaturesFolderRowWords
import io.cortexkit.alfonso.bridge.flat.InFeaturesFolderSheetWords as FlatInFeaturesFolderSheetWords
import io.cortexkit.alfonso.bridge.flat.InFeaturesFolderTappedTrouble as FlatInFeaturesFolderTappedTrouble
import io.cortexkit.alfonso.bridge.flat.InFeaturesFoldersPage as FlatInFeaturesFoldersPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesFoldersWords as FlatInFeaturesFoldersWords
import io.cortexkit.alfonso.bridge.flat.InFeaturesHeldAutomation as FlatInFeaturesHeldAutomation
import io.cortexkit.alfonso.bridge.flat.InFeaturesHireOf as FlatInFeaturesHireOf
import io.cortexkit.alfonso.bridge.flat.InFeaturesHiringAt as FlatInFeaturesHiringAt
import io.cortexkit.alfonso.bridge.flat.InFeaturesHiringAtVariant as FlatInFeaturesHiringAtVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesHiringPage as FlatInFeaturesHiringPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesHistoryLines as FlatInFeaturesHistoryLines
import io.cortexkit.alfonso.bridge.flat.InFeaturesHistoryPage as FlatInFeaturesHistoryPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesHistoryQuestionWords as FlatInFeaturesHistoryQuestionWords
import io.cortexkit.alfonso.bridge.flat.InFeaturesHistoryRowWords as FlatInFeaturesHistoryRowWords
import io.cortexkit.alfonso.bridge.flat.InFeaturesHistoryTrouble as FlatInFeaturesHistoryTrouble
import io.cortexkit.alfonso.bridge.flat.InFeaturesHistoryWords as FlatInFeaturesHistoryWords
import io.cortexkit.alfonso.bridge.flat.InFeaturesInFilter as FlatInFeaturesInFilter
import io.cortexkit.alfonso.bridge.flat.InFeaturesJourneyPage as FlatInFeaturesJourneyPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesLastWord as FlatInFeaturesLastWord
import io.cortexkit.alfonso.bridge.flat.InFeaturesLines as FlatInFeaturesLines
import io.cortexkit.alfonso.bridge.flat.InFeaturesLinkedServices as FlatInFeaturesLinkedServices
import io.cortexkit.alfonso.bridge.flat.InFeaturesLookRow as FlatInFeaturesLookRow
import io.cortexkit.alfonso.bridge.flat.InFeaturesLooksPage as FlatInFeaturesLooksPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesMadeOn as FlatInFeaturesMadeOn
import io.cortexkit.alfonso.bridge.flat.InFeaturesMakeupPage as FlatInFeaturesMakeupPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesMakeupPreviewPage as FlatInFeaturesMakeupPreviewPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesMakeupRefused as FlatInFeaturesMakeupRefused
import io.cortexkit.alfonso.bridge.flat.InFeaturesMakingNow as FlatInFeaturesMakingNow
import io.cortexkit.alfonso.bridge.flat.InFeaturesMembersComputer as FlatInFeaturesMembersComputer
import io.cortexkit.alfonso.bridge.flat.InFeaturesMembersPage as FlatInFeaturesMembersPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesNameOfModel as FlatInFeaturesNameOfModel
import io.cortexkit.alfonso.bridge.flat.InFeaturesNeedsOfSignIn as FlatInFeaturesNeedsOfSignIn
import io.cortexkit.alfonso.bridge.flat.InFeaturesNoticesPage as FlatInFeaturesNoticesPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpen as FlatInFeaturesOpen
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenAccount as FlatInFeaturesOpenAccount
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenAnswer as FlatInFeaturesOpenAnswer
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
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenTool as FlatInFeaturesOpenTool
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenVariant as FlatInFeaturesOpenVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenVerify as FlatInFeaturesOpenVerify
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenVerifyVariant as FlatInFeaturesOpenVerifyVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenWorker as FlatInFeaturesOpenWorker
import io.cortexkit.alfonso.bridge.flat.InFeaturesPackagePage as FlatInFeaturesPackagePage
import io.cortexkit.alfonso.bridge.flat.InFeaturesPackagePicture as FlatInFeaturesPackagePicture
import io.cortexkit.alfonso.bridge.flat.InFeaturesPage as FlatInFeaturesPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesPageVariant as FlatInFeaturesPageVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesPanelPage as FlatInFeaturesPanelPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesPart as FlatInFeaturesPart
import io.cortexkit.alfonso.bridge.flat.InFeaturesPartVariant as FlatInFeaturesPartVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesPickerPage as FlatInFeaturesPickerPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesPickerRow as FlatInFeaturesPickerRow
import io.cortexkit.alfonso.bridge.flat.InFeaturesPickerSection as FlatInFeaturesPickerSection
import io.cortexkit.alfonso.bridge.flat.InFeaturesPicks as FlatInFeaturesPicks
import io.cortexkit.alfonso.bridge.flat.InFeaturesPicksVariant as FlatInFeaturesPicksVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesPlaceRows as FlatInFeaturesPlaceRows
import io.cortexkit.alfonso.bridge.flat.InFeaturesPlaceToMake as FlatInFeaturesPlaceToMake
import io.cortexkit.alfonso.bridge.flat.InFeaturesPlaceToMakeVariant as FlatInFeaturesPlaceToMakeVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesPluginTopic as FlatInFeaturesPluginTopic
import io.cortexkit.alfonso.bridge.flat.InFeaturesProfilePage as FlatInFeaturesProfilePage
import io.cortexkit.alfonso.bridge.flat.InFeaturesProgramsPage as FlatInFeaturesProgramsPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesProjectPage as FlatInFeaturesProjectPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesProjectWords as FlatInFeaturesProjectWords
import io.cortexkit.alfonso.bridge.flat.InFeaturesProposalNow as FlatInFeaturesProposalNow
import io.cortexkit.alfonso.bridge.flat.InFeaturesProposalNowVariant as FlatInFeaturesProposalNowVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesQuotasComputer as FlatInFeaturesQuotasComputer
import io.cortexkit.alfonso.bridge.flat.InFeaturesQuotasPage as FlatInFeaturesQuotasPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesReachAt as FlatInFeaturesReachAt
import io.cortexkit.alfonso.bridge.flat.InFeaturesReachAtVariant as FlatInFeaturesReachAtVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesReachPage as FlatInFeaturesReachPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesRecoveryPage as FlatInFeaturesRecoveryPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesRecoveryPageVariant as FlatInFeaturesRecoveryPageVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesRefusedMessage as FlatInFeaturesRefusedMessage
import io.cortexkit.alfonso.bridge.flat.InFeaturesRegisterWords as FlatInFeaturesRegisterWords
import io.cortexkit.alfonso.bridge.flat.InFeaturesRegisterWordsVariant as FlatInFeaturesRegisterWordsVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesRestoreCause as FlatInFeaturesRestoreCause
import io.cortexkit.alfonso.bridge.flat.InFeaturesRestoreChecklist as FlatInFeaturesRestoreChecklist
import io.cortexkit.alfonso.bridge.flat.InFeaturesRestoreNotice as FlatInFeaturesRestoreNotice
import io.cortexkit.alfonso.bridge.flat.InFeaturesRestorePage as FlatInFeaturesRestorePage
import io.cortexkit.alfonso.bridge.flat.InFeaturesRestorePart as FlatInFeaturesRestorePart
import io.cortexkit.alfonso.bridge.flat.InFeaturesRestoreProgress as FlatInFeaturesRestoreProgress
import io.cortexkit.alfonso.bridge.flat.InFeaturesRestoreRun as FlatInFeaturesRestoreRun
import io.cortexkit.alfonso.bridge.flat.InFeaturesRestoreTask as FlatInFeaturesRestoreTask
import io.cortexkit.alfonso.bridge.flat.InFeaturesReviewButton as FlatInFeaturesReviewButton
import io.cortexkit.alfonso.bridge.flat.InFeaturesReviewCard as FlatInFeaturesReviewCard
import io.cortexkit.alfonso.bridge.flat.InFeaturesReviewDetail as FlatInFeaturesReviewDetail
import io.cortexkit.alfonso.bridge.flat.InFeaturesReviewDetailVariant as FlatInFeaturesReviewDetailVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesReviewLink as FlatInFeaturesReviewLink
import io.cortexkit.alfonso.bridge.flat.InFeaturesReviewNotice as FlatInFeaturesReviewNotice
import io.cortexkit.alfonso.bridge.flat.InFeaturesReviewPage as FlatInFeaturesReviewPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesReviewReminder as FlatInFeaturesReviewReminder
import io.cortexkit.alfonso.bridge.flat.InFeaturesRowExplanation as FlatInFeaturesRowExplanation
import io.cortexkit.alfonso.bridge.flat.InFeaturesRowWords as FlatInFeaturesRowWords
import io.cortexkit.alfonso.bridge.flat.InFeaturesRunExplanation as FlatInFeaturesRunExplanation
import io.cortexkit.alfonso.bridge.flat.InFeaturesRunPage as FlatInFeaturesRunPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesRunsOn as FlatInFeaturesRunsOn
import io.cortexkit.alfonso.bridge.flat.InFeaturesSecretsFonso as FlatInFeaturesSecretsFonso
import io.cortexkit.alfonso.bridge.flat.InFeaturesSecretsPage as FlatInFeaturesSecretsPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesSetupPage as FlatInFeaturesSetupPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesSetupRefused as FlatInFeaturesSetupRefused
import io.cortexkit.alfonso.bridge.flat.InFeaturesShellsPage as FlatInFeaturesShellsPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesSignInsAt as FlatInFeaturesSignInsAt
import io.cortexkit.alfonso.bridge.flat.InFeaturesSignInsAtVariant as FlatInFeaturesSignInsAtVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesSignInsPage as FlatInFeaturesSignInsPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesStartedBy as FlatInFeaturesStartedBy
import io.cortexkit.alfonso.bridge.flat.InFeaturesStepsPiece as FlatInFeaturesStepsPiece
import io.cortexkit.alfonso.bridge.flat.InFeaturesTaken as FlatInFeaturesTaken
import io.cortexkit.alfonso.bridge.flat.InFeaturesThreadsPage as FlatInFeaturesThreadsPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesUnfinishedFile as FlatInFeaturesUnfinishedFile
import io.cortexkit.alfonso.bridge.flat.InFeaturesVaultHold as FlatInFeaturesVaultHold
import io.cortexkit.alfonso.bridge.flat.InFeaturesVerifyPage as FlatInFeaturesVerifyPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesWhole as FlatInFeaturesWhole
import io.cortexkit.alfonso.bridge.flat.InFeaturesWholeVariant as FlatInFeaturesWholeVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesWhom as FlatInFeaturesWhom
import io.cortexkit.alfonso.bridge.flat.InFeaturesWorkerPage as FlatInFeaturesWorkerPage
import io.cortexkit.alfonso.bridge.flat.PairOfComputerKeyAndComputerName as FlatPairOfComputerKeyAndComputerName
import io.cortexkit.alfonso.bridge.flat.PairOfComputerKeyAndInApprovalNotHere as FlatPairOfComputerKeyAndInApprovalNotHere
import io.cortexkit.alfonso.bridge.flat.PairOfComputerKeyAndInInstallAsked as FlatPairOfComputerKeyAndInInstallAsked
import io.cortexkit.alfonso.bridge.flat.PairOfComputerKeyAndInProgramsProgram as FlatPairOfComputerKeyAndInProgramsProgram
import io.cortexkit.alfonso.bridge.flat.PairOfFonsoIdAndFace as FlatPairOfFonsoIdAndFace
import io.cortexkit.alfonso.bridge.flat.PairOfFonsoIdAndInSentencesSentence as FlatPairOfFonsoIdAndInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.PairOfInHistoryWhoseAndInSentencesSentence as FlatPairOfInHistoryWhoseAndInSentencesSentence
import io.cortexkit.alfonso.bridge.history.Whose as WhoseOfHistory
import io.cortexkit.alfonso.bridge.install.Asked as AskedOfInstall
import io.cortexkit.alfonso.bridge.programs.Program as ProgramOfPrograms
import io.cortexkit.alfonso.bridge.sentences.Sentence as SentenceOfSentences

/** Each function puts one value into the buffer and returns its place there. */
internal class FeaturesDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inFeaturesPage(from: PageOfFeatures): Int = when (from) {
        is PageOfFeatures.Programs -> {
            val programsPage = inFeaturesProgramsPage(from.programsPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Programs)
            FlatInFeaturesPage.addProgramsPage(to, programsPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Run -> {
            val runPage = inFeaturesRunPage(from.runPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Run)
            FlatInFeaturesPage.addRunPage(to, runPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Budgets -> {
            val budgetsPage = inFeaturesBudgetsPage(from.budgetsPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Budgets)
            FlatInFeaturesPage.addBudgetsPage(to, budgetsPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.SignIns -> {
            val signInsPage = inFeaturesSignInsPage(from.signInsPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.SignIns)
            FlatInFeaturesPage.addSignInsPage(to, signInsPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Secrets -> {
            val secretsPage = inFeaturesSecretsPage(from.secretsPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Secrets)
            FlatInFeaturesPage.addSecretsPage(to, secretsPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Shells -> {
            val shellsPage = inFeaturesShellsPage(from.shellsPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Shells)
            FlatInFeaturesPage.addShellsPage(to, shellsPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Verify -> {
            val verifyPage = inFeaturesVerifyPage(from.verifyPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Verify)
            FlatInFeaturesPage.addVerifyPage(to, verifyPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Folders -> {
            val foldersPage = inFeaturesFoldersPage(from.foldersPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Folders)
            FlatInFeaturesPage.addFoldersPage(to, foldersPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.History -> {
            val historyPage = inFeaturesHistoryPage(from.historyPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.History)
            FlatInFeaturesPage.addHistoryPage(to, historyPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Profile -> {
            val profilePage = inFeaturesProfilePage(from.profilePage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Profile)
            FlatInFeaturesPage.addProfilePage(to, profilePage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Reach -> {
            val reachPage = inFeaturesReachPage(from.reachPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Reach)
            FlatInFeaturesPage.addReachPage(to, reachPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Hiring -> {
            val hiringPage = inFeaturesHiringPage(from.hiringPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Hiring)
            FlatInFeaturesPage.addHiringPage(to, hiringPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Setup -> {
            val setupPage = inFeaturesSetupPage(from.setupPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Setup)
            FlatInFeaturesPage.addSetupPage(to, setupPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Journey -> {
            val journeyPage = inFeaturesJourneyPage(from.journeyPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Journey)
            FlatInFeaturesPage.addJourneyPage(to, journeyPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Automations -> {
            val automationsPage = inFeaturesAutomationsPage(from.automationsPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Automations)
            FlatInFeaturesPage.addAutomationsPage(to, automationsPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Project -> {
            val projectPage = inFeaturesProjectPage(from.projectPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Project)
            FlatInFeaturesPage.addProjectPage(to, projectPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Makeup -> {
            val makeupPage = inFeaturesMakeupPage(from.makeupPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Makeup)
            FlatInFeaturesPage.addMakeupPage(to, makeupPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.MakeupPreview -> {
            val makeupPreviewPage = inFeaturesMakeupPreviewPage(from.makeupPreviewPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.MakeupPreview)
            FlatInFeaturesPage.addMakeupPreviewPage(to, makeupPreviewPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Context -> {
            val contextPage = inFeaturesContextPage(from.contextPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Context)
            FlatInFeaturesPage.addContextPage(to, contextPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Notices -> {
            val noticesPage = inFeaturesNoticesPage(from.noticesPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Notices)
            FlatInFeaturesPage.addNoticesPage(to, noticesPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Quotas -> {
            val quotasPage = inFeaturesQuotasPage(from.quotasPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Quotas)
            FlatInFeaturesPage.addQuotasPage(to, quotasPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Panel -> {
            val panelPage = inFeaturesPanelPage(from.panelPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Panel)
            FlatInFeaturesPage.addPanelPage(to, panelPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Catalog -> {
            val catalogPage = inFeaturesCatalogPage(from.catalogPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Catalog)
            FlatInFeaturesPage.addCatalogPage(to, catalogPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Connections -> {
            val connectionsPage = inFeaturesConnectionsPage(from.connectionsPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Connections)
            FlatInFeaturesPage.addConnectionsPage(to, connectionsPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Recovery -> {
            val recoveryPage = inFeaturesRecoveryPage(from.recoveryPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Recovery)
            FlatInFeaturesPage.addRecoveryPage(to, recoveryPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Threads -> {
            val threadsPage = inFeaturesThreadsPage(from.threadsPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Threads)
            FlatInFeaturesPage.addThreadsPage(to, threadsPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Artifacts -> {
            val page = all.artifacts.inArtifactsPage(from.page)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Artifacts)
            FlatInFeaturesPage.addPage(to, page)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Members -> {
            val membersPage = inFeaturesMembersPage(from.membersPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Members)
            FlatInFeaturesPage.addMembersPage(to, membersPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Worker -> {
            val workerPage = inFeaturesWorkerPage(from.workerPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Worker)
            FlatInFeaturesPage.addWorkerPage(to, workerPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Restore -> {
            val restorePage = inFeaturesRestorePage(from.restorePage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Restore)
            FlatInFeaturesPage.addRestorePage(to, restorePage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.ComputerDevices -> {
            val computerDevicesPage = inFeaturesComputerDevicesPage(from.computerDevicesPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.ComputerDevices)
            FlatInFeaturesPage.addComputerDevicesPage(to, computerDevicesPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.Mail -> {
            val mailPage = all.mail.inMailMailContent(from.mailPage)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.Mail)
            FlatInFeaturesPage.addMailPage(to, mailPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
        is PageOfFeatures.AllComputers -> {
            val allComputersPage = all.computers.inComputersPage(from.page)
            FlatInFeaturesPage.startInFeaturesPage(to)
            FlatInFeaturesPage.addVariant(to, FlatInFeaturesPageVariant.AllComputers)
            FlatInFeaturesPage.addAllComputersPage(to, allComputersPage)
            FlatInFeaturesPage.endInFeaturesPage(to)
        }
    }

    fun inFeaturesProgramsPage(from: ProgramsPageOfFeatures): Int {
        val cards = places(from.cards) { inFeaturesCardOfMessage(it) }
        val signIns = places(from.signIns) { inFeaturesNeedsOfSignIn(it) }
        val sheet = from.sheet?.let { all.programs.inProgramsSheet(it) } ?: 0
        val computers = places(from.computers) { pairOfComputerKeyAndComputerName(it) }
        FlatInFeaturesProgramsPage.startInFeaturesProgramsPage(to)
        FlatInFeaturesProgramsPage.addCards(to, cards)
        FlatInFeaturesProgramsPage.addSignIns(to, signIns)
        FlatInFeaturesProgramsPage.addSheet(to, sheet)
        FlatInFeaturesProgramsPage.addComputers(to, computers)
        return FlatInFeaturesProgramsPage.endInFeaturesProgramsPage(to)
    }

    fun inFeaturesCardOfMessage(from: CardOfMessageOfFeatures): Int {
        val id = text(from.id.text)
        val card = all.programs.inProgramsCard(from.card)
        FlatInFeaturesCardOfMessage.startInFeaturesCardOfMessage(to)
        FlatInFeaturesCardOfMessage.addId(to, id)
        FlatInFeaturesCardOfMessage.addCard(to, card)
        return FlatInFeaturesCardOfMessage.endInFeaturesCardOfMessage(to)
    }

    fun inFeaturesNeedsOfSignIn(from: NeedsOfSignInOfFeatures): Int {
        val computer = text(from.computer.text)
        val signIn = text(from.signIn)
        val needs = all.programs.inProgramsNeeds(from.needs)
        FlatInFeaturesNeedsOfSignIn.startInFeaturesNeedsOfSignIn(to)
        FlatInFeaturesNeedsOfSignIn.addComputer(to, computer)
        FlatInFeaturesNeedsOfSignIn.addSignIn(to, signIn)
        FlatInFeaturesNeedsOfSignIn.addNeeds(to, needs)
        return FlatInFeaturesNeedsOfSignIn.endInFeaturesNeedsOfSignIn(to)
    }

    fun inFeaturesRunPage(from: RunPageOfFeatures): Int {
        val computer = from.computer?.let { inFeaturesRunsOn(it) } ?: 0
        val by = from.by?.let { inFeaturesStartedBy(it) } ?: 0
        val stands = all.run.inRunStands(from.stands)
        val shown = from.shown?.let { all.run.inRunShown(it) } ?: 0
        FlatInFeaturesRunPage.startInFeaturesRunPage(to)
        FlatInFeaturesRunPage.addComputer(to, computer)
        FlatInFeaturesRunPage.addBy(to, by)
        FlatInFeaturesRunPage.addStands(to, stands)
        FlatInFeaturesRunPage.addShown(to, shown)
        return FlatInFeaturesRunPage.endInFeaturesRunPage(to)
    }

    fun inFeaturesRunsOn(from: RunsOnOfFeatures): Int {
        val name = all.views.computerName(from.name)
        val reach = all.views.reach(from.reach)
        FlatInFeaturesRunsOn.startInFeaturesRunsOn(to)
        FlatInFeaturesRunsOn.addName(to, name)
        FlatInFeaturesRunsOn.addReach(to, reach)
        return FlatInFeaturesRunsOn.endInFeaturesRunsOn(to)
    }

    fun inFeaturesStartedBy(from: StartedByOfFeatures): Int {
        val id = text(from.id.text)
        val name = from.name?.let { text(it) } ?: 0
        val face = all.views.face(from.face)
        FlatInFeaturesStartedBy.startInFeaturesStartedBy(to)
        FlatInFeaturesStartedBy.addId(to, id)
        FlatInFeaturesStartedBy.addName(to, name)
        FlatInFeaturesStartedBy.addFace(to, face)
        return FlatInFeaturesStartedBy.endInFeaturesStartedBy(to)
    }

    fun inFeaturesBudgetsPage(from: BudgetsPageOfFeatures): Int {
        val page = all.budgets.inBudgetsPage(from.page)
        val check = all.budgets.inBudgetsCheckPage(from.check)
        val faces = places(from.faces.entries) { pairOfFonsoIdAndFace(it.toPair()) }
        val computers = places(from.computers.entries) { pairOfComputerKeyAndComputerName(it.toPair()) }
        FlatInFeaturesBudgetsPage.startInFeaturesBudgetsPage(to)
        FlatInFeaturesBudgetsPage.addPage(to, page)
        FlatInFeaturesBudgetsPage.addCheck(to, check)
        FlatInFeaturesBudgetsPage.addFaces(to, faces)
        FlatInFeaturesBudgetsPage.addComputers(to, computers)
        return FlatInFeaturesBudgetsPage.endInFeaturesBudgetsPage(to)
    }

    fun inFeaturesSignInsPage(from: SignInsPageOfFeatures): Int {
        val at = inFeaturesSignInsAt(from.at)
        val search = text(from.search)
        val list = all.signins.inSigninsPage(from.list)
        val vaultHolds = places(from.vaultHolds) { inFeaturesVaultHold(it) }
        val focus = from.focus?.let { all.signins.inSigninsPlace(it) } ?: 0
        val row = from.row?.let { all.signins.inSigninsRow(it) } ?: 0
        val one = from.one?.let { all.signins.inSigninsSignInPage(it) } ?: 0
        val access = from.access?.let { all.signins.inSigninsAccessPage(it) } ?: 0
        val sheet = from.sheet?.let { all.signins.inSigninsSheet(it) } ?: 0
        val linkedServices = from.linkedServices?.let { inFeaturesLinkedServices(it) } ?: 0
        val troubles = places(from.troubles) { all.feature.causeOn(it) }
        FlatInFeaturesSignInsPage.startInFeaturesSignInsPage(to)
        FlatInFeaturesSignInsPage.addAt(to, at)
        FlatInFeaturesSignInsPage.addSearch(to, search)
        FlatInFeaturesSignInsPage.addList(to, list)
        FlatInFeaturesSignInsPage.addVaultHolds(to, vaultHolds)
        FlatInFeaturesSignInsPage.addFocus(to, focus)
        FlatInFeaturesSignInsPage.addRow(to, row)
        FlatInFeaturesSignInsPage.addOne(to, one)
        FlatInFeaturesSignInsPage.addAccess(to, access)
        FlatInFeaturesSignInsPage.addSheet(to, sheet)
        FlatInFeaturesSignInsPage.addLinkedServices(to, linkedServices)
        FlatInFeaturesSignInsPage.addTroubles(to, troubles)
        return FlatInFeaturesSignInsPage.endInFeaturesSignInsPage(to)
    }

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

    fun inFeaturesVaultHold(from: VaultHoldOfFeatures): Int {
        val computer = text(from.computer.text)
        val words = all.approvalwords.inApprovalwordsVaultHoldWords(from.words)
        FlatInFeaturesVaultHold.startInFeaturesVaultHold(to)
        FlatInFeaturesVaultHold.addComputer(to, computer)
        FlatInFeaturesVaultHold.addWords(to, words)
        return FlatInFeaturesVaultHold.endInFeaturesVaultHold(to)
    }

    fun inFeaturesLinkedServices(from: LinkedServicesOfFeatures): Int {
        val rows = places(from.rows) { all.connections.inConnectionsLinkedService(it) }
        FlatInFeaturesLinkedServices.startInFeaturesLinkedServices(to)
        FlatInFeaturesLinkedServices.addRows(to, rows)
        FlatInFeaturesLinkedServices.addStatus(to, from.status.ordinal)
        return FlatInFeaturesLinkedServices.endInFeaturesLinkedServices(to)
    }

    fun inFeaturesSecretsPage(from: SecretsPageOfFeatures): Int {
        val list = from.list?.let { all.secrets.inSecretsPage(it) } ?: 0
        val vaultHolds = places(from.vaultHolds) { inFeaturesVaultHold(it) }
        val search = text(from.search)
        val sheet = from.sheet?.let { all.secrets.inSecretsSheet(it) } ?: 0
        val fonsos = places(from.fonsos) { inFeaturesSecretsFonso(it) }
        val computers = places(from.computers) { pairOfComputerKeyAndComputerName(it) }
        val cantSign = from.cantSign?.let { all.approval.inApprovalNotHere(it) } ?: 0
        val cantSignBeside = places(from.cantSignBeside) { pairOfComputerKeyAndInApprovalNotHere(it) }
        val savedPrograms = places(from.savedPrograms) { all.programs.inProgramsLine(it) }
        FlatInFeaturesSecretsPage.startInFeaturesSecretsPage(to)
        FlatInFeaturesSecretsPage.addList(to, list)
        FlatInFeaturesSecretsPage.addVaultHolds(to, vaultHolds)
        FlatInFeaturesSecretsPage.addSearch(to, search)
        FlatInFeaturesSecretsPage.addSheet(to, sheet)
        FlatInFeaturesSecretsPage.addFonsos(to, fonsos)
        FlatInFeaturesSecretsPage.addComputers(to, computers)
        FlatInFeaturesSecretsPage.addCantSign(to, cantSign)
        FlatInFeaturesSecretsPage.addCantSignBeside(to, cantSignBeside)
        FlatInFeaturesSecretsPage.addSavedPrograms(to, savedPrograms)
        return FlatInFeaturesSecretsPage.endInFeaturesSecretsPage(to)
    }

    fun inFeaturesSecretsFonso(from: SecretsFonsoOfFeatures): Int {
        val id = text(from.id.text)
        val name = from.name?.let { text(it) } ?: 0
        val project = from.project?.let { text(it) } ?: 0
        val face = all.views.face(from.face)
        FlatInFeaturesSecretsFonso.startInFeaturesSecretsFonso(to)
        FlatInFeaturesSecretsFonso.addId(to, id)
        FlatInFeaturesSecretsFonso.addName(to, name)
        FlatInFeaturesSecretsFonso.addProject(to, project)
        FlatInFeaturesSecretsFonso.addFace(to, face)
        return FlatInFeaturesSecretsFonso.endInFeaturesSecretsFonso(to)
    }

    fun inFeaturesShellsPage(from: ShellsPageOfFeatures): Int {
        val computer = from.computer?.let { all.views.computerName(it) } ?: 0
        val list = from.list?.let { all.shells.inShellsCommands(it) } ?: 0
        val shell = from.shell?.let { all.shells.inShellsShellPage(it) } ?: 0
        val lines = from.lines?.let { inFeaturesLines(it) } ?: 0
        val taken = from.taken?.let { inFeaturesTaken(it) } ?: 0
        FlatInFeaturesShellsPage.startInFeaturesShellsPage(to)
        FlatInFeaturesShellsPage.addComputer(to, computer)
        FlatInFeaturesShellsPage.addList(to, list)
        FlatInFeaturesShellsPage.addShell(to, shell)
        FlatInFeaturesShellsPage.addLines(to, lines)
        FlatInFeaturesShellsPage.addTaken(to, taken)
        return FlatInFeaturesShellsPage.endInFeaturesShellsPage(to)
    }

    fun inFeaturesLines(from: LinesOfFeatures): Int {
        val part = inFeaturesPart(from.part)
        val lines = all.shells.inShellsStepLines(from.lines)
        FlatInFeaturesLines.startInFeaturesLines(to)
        FlatInFeaturesLines.addPart(to, part)
        FlatInFeaturesLines.addLines(to, lines)
        return FlatInFeaturesLines.endInFeaturesLines(to)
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

    fun inFeaturesTaken(from: TakenOfFeatures): Int {
        val what = inFeaturesWhole(from.what)
        FlatInFeaturesTaken.startInFeaturesTaken(to)
        FlatInFeaturesTaken.addNth(to, from.nth)
        FlatInFeaturesTaken.addWhat(to, what)
        return FlatInFeaturesTaken.endInFeaturesTaken(to)
    }

    fun inFeaturesWhole(from: WholeOfFeatures): Int = when (from) {
        is WholeOfFeatures.Copied -> {
            val copied = all.shells.inShellsCopied(from.copied)
            FlatInFeaturesWhole.startInFeaturesWhole(to)
            FlatInFeaturesWhole.addVariant(to, FlatInFeaturesWholeVariant.Copied)
            FlatInFeaturesWhole.addCopied(to, copied)
            FlatInFeaturesWhole.endInFeaturesWhole(to)
        }
        is WholeOfFeatures.Shared -> {
            val text = text(from.text)
            FlatInFeaturesWhole.startInFeaturesWhole(to)
            FlatInFeaturesWhole.addVariant(to, FlatInFeaturesWholeVariant.Shared)
            FlatInFeaturesWhole.addText(to, text)
            FlatInFeaturesWhole.endInFeaturesWhole(to)
        }
    }

    fun inFeaturesVerifyPage(from: VerifyPageOfFeatures): Int {
        val sheet = from.sheet?.let { all.verify.inVerifySheet(it) } ?: 0
        val computer = from.computer?.let { all.views.computerName(it) } ?: 0
        val said = from.said?.let { inFeaturesLastWord(it) } ?: 0
        FlatInFeaturesVerifyPage.startInFeaturesVerifyPage(to)
        FlatInFeaturesVerifyPage.addSheet(to, sheet)
        FlatInFeaturesVerifyPage.addComputer(to, computer)
        FlatInFeaturesVerifyPage.addSaid(to, said)
        return FlatInFeaturesVerifyPage.endInFeaturesVerifyPage(to)
    }

    fun inFeaturesLastWord(from: LastWordOfFeatures): Int {
        val computer = from.computer?.let { all.views.computerName(it) } ?: 0
        FlatInFeaturesLastWord.startInFeaturesLastWord(to)
        FlatInFeaturesLastWord.addNth(to, from.nth)
        FlatInFeaturesLastWord.addComputer(to, computer)
        FlatInFeaturesLastWord.addWhat(to, from.what.ordinal)
        return FlatInFeaturesLastWord.endInFeaturesLastWord(to)
    }

    fun inFeaturesFoldersPage(from: FoldersPageOfFeatures): Int {
        val on = all.views.computerName(from.on)
        val its = all.folders.inFoldersPage(from.its)
        val words = inFeaturesFoldersWords(from.words)
        val trouble = from.trouble?.let { all.causes.inCausesTrouble(it) } ?: 0
        val rowTroubles = places(from.rowTroubles) { inFeaturesFolderRowTrouble(it) }
        val tappedTroubles = places(from.tappedTroubles) { inFeaturesFolderTappedTrouble(it) }
        FlatInFeaturesFoldersPage.startInFeaturesFoldersPage(to)
        FlatInFeaturesFoldersPage.addOn(to, on)
        FlatInFeaturesFoldersPage.addIsStarting(to, from.isStarting)
        FlatInFeaturesFoldersPage.addIts(to, its)
        FlatInFeaturesFoldersPage.addWords(to, words)
        FlatInFeaturesFoldersPage.addTrouble(to, trouble)
        FlatInFeaturesFoldersPage.addRowTroubles(to, rowTroubles)
        FlatInFeaturesFoldersPage.addTappedTroubles(to, tappedTroubles)
        return FlatInFeaturesFoldersPage.endInFeaturesFoldersPage(to)
    }

    fun inFeaturesFoldersWords(from: FoldersWordsOfFeatures): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val warning = all.sentences.inSentencesSentence(from.warning)
        val workspaces = all.sentences.inSentencesSentence(from.workspaces)
        val projects = all.sentences.inSentencesSentence(from.projects)
        val notes = places(from.notes) { all.sentences.inSentencesSentence(it) }
        val retry = from.retry?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val rows = places(from.rows) { inFeaturesFolderRowWords(it) }
        val tapped = places(from.tapped) { all.sentences.inSentencesSentence(it) }
        val sheet = from.sheet?.let { inFeaturesFolderSheetWords(it) } ?: 0
        FlatInFeaturesFoldersWords.startInFeaturesFoldersWords(to)
        FlatInFeaturesFoldersWords.addTitle(to, title)
        FlatInFeaturesFoldersWords.addWarning(to, warning)
        FlatInFeaturesFoldersWords.addWorkspaces(to, workspaces)
        FlatInFeaturesFoldersWords.addProjects(to, projects)
        FlatInFeaturesFoldersWords.addNotes(to, notes)
        FlatInFeaturesFoldersWords.addRetry(to, retry)
        FlatInFeaturesFoldersWords.addRows(to, rows)
        FlatInFeaturesFoldersWords.addTapped(to, tapped)
        FlatInFeaturesFoldersWords.addSheet(to, sheet)
        return FlatInFeaturesFoldersWords.endInFeaturesFoldersWords(to)
    }

    fun inFeaturesFolderRowWords(from: FolderRowWordsOfFeatures): Int {
        val row = text(from.row.text)
        val state = from.state?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val why = from.why?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInFeaturesFolderRowWords.startInFeaturesFolderRowWords(to)
        FlatInFeaturesFolderRowWords.addRow(to, row)
        FlatInFeaturesFolderRowWords.addState(to, state)
        FlatInFeaturesFolderRowWords.addWhy(to, why)
        return FlatInFeaturesFolderRowWords.endInFeaturesFolderRowWords(to)
    }

    fun inFeaturesFolderSheetWords(from: FolderSheetWordsOfFeatures): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val warning = all.sentences.inSentencesSentence(from.warning)
        val status = from.status?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val approve = all.sentences.inSentencesSentence(from.approve)
        FlatInFeaturesFolderSheetWords.startInFeaturesFolderSheetWords(to)
        FlatInFeaturesFolderSheetWords.addTitle(to, title)
        FlatInFeaturesFolderSheetWords.addWarning(to, warning)
        FlatInFeaturesFolderSheetWords.addStatus(to, status)
        FlatInFeaturesFolderSheetWords.addApprove(to, approve)
        return FlatInFeaturesFolderSheetWords.endInFeaturesFolderSheetWords(to)
    }

    fun inFeaturesFolderRowTrouble(from: FolderRowTroubleOfFeatures): Int {
        val row = text(from.row.text)
        val trouble = all.causes.inCausesTrouble(from.trouble)
        FlatInFeaturesFolderRowTrouble.startInFeaturesFolderRowTrouble(to)
        FlatInFeaturesFolderRowTrouble.addRow(to, row)
        FlatInFeaturesFolderRowTrouble.addTrouble(to, trouble)
        return FlatInFeaturesFolderRowTrouble.endInFeaturesFolderRowTrouble(to)
    }

    fun inFeaturesFolderTappedTrouble(from: FolderTappedTroubleOfFeatures): Int {
        val trouble = all.causes.inCausesTrouble(from.trouble)
        FlatInFeaturesFolderTappedTrouble.startInFeaturesFolderTappedTrouble(to)
        FlatInFeaturesFolderTappedTrouble.addAt(to, from.at)
        FlatInFeaturesFolderTappedTrouble.addTrouble(to, trouble)
        return FlatInFeaturesFolderTappedTrouble.endInFeaturesFolderTappedTrouble(to)
    }

    fun inFeaturesHistoryPage(from: HistoryPageOfFeatures): Int {
        val its = all.history.inHistoryPage(from.its)
        val words = inFeaturesHistoryWords(from.words)
        val answer = from.answer?.let { inFeaturesOpenAnswer(it) } ?: 0
        val question = from.question?.let { all.history.inHistoryQuestion(it) } ?: 0
        val faces = places(from.faces) { inFeaturesFaceOf(it) }
        val troubles = places(from.troubles) { inFeaturesHistoryTrouble(it) }
        FlatInFeaturesHistoryPage.startInFeaturesHistoryPage(to)
        FlatInFeaturesHistoryPage.addIts(to, its)
        FlatInFeaturesHistoryPage.addWords(to, words)
        FlatInFeaturesHistoryPage.addAnswer(to, answer)
        FlatInFeaturesHistoryPage.addQuestion(to, question)
        FlatInFeaturesHistoryPage.addFaces(to, faces)
        FlatInFeaturesHistoryPage.addTroubles(to, troubles)
        return FlatInFeaturesHistoryPage.endInFeaturesHistoryPage(to)
    }

    fun inFeaturesHistoryWords(from: HistoryWordsOfFeatures): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val answeredBy = all.sentences.inSentencesSentence(from.answeredBy)
        val by = places(from.by) { pairOfInHistoryWhoseAndInSentencesSentence(it) }
        val fonso = all.sentences.inSentencesSentence(from.fonso)
        val allFonsos = all.sentences.inSentencesSentence(from.allFonsos)
        val fonsos = places(from.fonsos) { all.sentences.inSentencesSentence(it) }
        val empty = from.empty?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val showAll = from.showAll?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val older = from.older?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val notes = places(from.notes) { inFeaturesHistoryLines(it) }
        val pull = from.pull?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val delete = places(from.delete) { all.sentences.inSentencesSentence(it) }
        val deletions = places(from.deletions) { inFeaturesHistoryLines(it) }
        val rows = places(from.rows) { inFeaturesHistoryRowWords(it) }
        val question = from.question?.let { inFeaturesHistoryQuestionWords(it) } ?: 0
        FlatInFeaturesHistoryWords.startInFeaturesHistoryWords(to)
        FlatInFeaturesHistoryWords.addTitle(to, title)
        FlatInFeaturesHistoryWords.addAnsweredBy(to, answeredBy)
        FlatInFeaturesHistoryWords.addBy(to, by)
        FlatInFeaturesHistoryWords.addFonso(to, fonso)
        FlatInFeaturesHistoryWords.addAllFonsos(to, allFonsos)
        FlatInFeaturesHistoryWords.addFonsos(to, fonsos)
        FlatInFeaturesHistoryWords.addEmpty(to, empty)
        FlatInFeaturesHistoryWords.addShowAll(to, showAll)
        FlatInFeaturesHistoryWords.addOlder(to, older)
        FlatInFeaturesHistoryWords.addNotes(to, notes)
        FlatInFeaturesHistoryWords.addPull(to, pull)
        FlatInFeaturesHistoryWords.addDelete(to, delete)
        FlatInFeaturesHistoryWords.addDeletions(to, deletions)
        FlatInFeaturesHistoryWords.addRows(to, rows)
        FlatInFeaturesHistoryWords.addQuestion(to, question)
        return FlatInFeaturesHistoryWords.endInFeaturesHistoryWords(to)
    }

    fun inFeaturesHistoryLines(from: HistoryLinesOfFeatures): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val text = from.text?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInFeaturesHistoryLines.startInFeaturesHistoryLines(to)
        FlatInFeaturesHistoryLines.addTitle(to, title)
        FlatInFeaturesHistoryLines.addText(to, text)
        return FlatInFeaturesHistoryLines.endInFeaturesHistoryLines(to)
    }

    fun inFeaturesHistoryRowWords(from: HistoryRowWordsOfFeatures): Int {
        val title = from.title?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val asker = places(from.asker) { inFeaturesAnswerByline(it) }
        val answer = from.answer?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val by = all.sentences.inSentencesSentence(from.by)
        FlatInFeaturesHistoryRowWords.startInFeaturesHistoryRowWords(to)
        FlatInFeaturesHistoryRowWords.addTitle(to, title)
        FlatInFeaturesHistoryRowWords.addAsker(to, asker)
        FlatInFeaturesHistoryRowWords.addAnswer(to, answer)
        FlatInFeaturesHistoryRowWords.addBy(to, by)
        return FlatInFeaturesHistoryRowWords.endInFeaturesHistoryRowWords(to)
    }

    fun inFeaturesAnswerByline(from: AnswerBylineOfFeatures): Int = when (from) {
        is AnswerBylineOfFeatures.Words -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatInFeaturesAnswerByline.startInFeaturesAnswerByline(to)
            FlatInFeaturesAnswerByline.addVariant(to, FlatInFeaturesAnswerBylineVariant.Words)
            FlatInFeaturesAnswerByline.addSentence(to, sentence)
            FlatInFeaturesAnswerByline.endInFeaturesAnswerByline(to)
        }
        is AnswerBylineOfFeatures.AsWritten -> {
            val text = text(from.text)
            FlatInFeaturesAnswerByline.startInFeaturesAnswerByline(to)
            FlatInFeaturesAnswerByline.addVariant(to, FlatInFeaturesAnswerBylineVariant.AsWritten)
            FlatInFeaturesAnswerByline.addText(to, text)
            FlatInFeaturesAnswerByline.endInFeaturesAnswerByline(to)
        }
    }

    fun inFeaturesHistoryQuestionWords(from: HistoryQuestionWordsOfFeatures): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val paragraphs = places(from.paragraphs) { all.sentences.inSentencesSentence(it) }
        val button = all.sentences.inSentencesSentence(from.button)
        FlatInFeaturesHistoryQuestionWords.startInFeaturesHistoryQuestionWords(to)
        FlatInFeaturesHistoryQuestionWords.addTitle(to, title)
        FlatInFeaturesHistoryQuestionWords.addParagraphs(to, paragraphs)
        FlatInFeaturesHistoryQuestionWords.addButton(to, button)
        return FlatInFeaturesHistoryQuestionWords.endInFeaturesHistoryQuestionWords(to)
    }

    fun inFeaturesOpenAnswer(from: OpenAnswerOfFeatures): Int {
        val its = all.history.inHistoryAnswer(from.its)
        val face = from.face?.let { all.views.face(it) } ?: 0
        val words = inFeaturesAnswerWords(from.words)
        FlatInFeaturesOpenAnswer.startInFeaturesOpenAnswer(to)
        FlatInFeaturesOpenAnswer.addIts(to, its)
        FlatInFeaturesOpenAnswer.addFace(to, face)
        FlatInFeaturesOpenAnswer.addWords(to, words)
        return FlatInFeaturesOpenAnswer.endInFeaturesOpenAnswer(to)
    }

    fun inFeaturesAnswerWords(from: AnswerWordsOfFeatures): Int {
        val page = all.sentences.inSentencesSentence(from.page)
        val title = from.title?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val byline = places(from.byline) { inFeaturesAnswerByline(it) }
        val allowedHeading = from.allowedHeading?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val refusedHeading = from.refusedHeading?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val heading = all.sentences.inSentencesSentence(from.heading)
        val answer = from.answer?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val moment = all.sentences.inSentencesSentence(from.moment)
        val itsFrom = inFeaturesAnswerFact(from.from)
        val verified = from.verified?.let { inFeaturesAnswerFact(it) } ?: 0
        val notes = places(from.notes) { all.sentences.inSentencesSentence(it) }
        val permissions = places(from.permissions) { all.sentences.inSentencesSentence(it) }
        FlatInFeaturesAnswerWords.startInFeaturesAnswerWords(to)
        FlatInFeaturesAnswerWords.addPage(to, page)
        FlatInFeaturesAnswerWords.addTitle(to, title)
        FlatInFeaturesAnswerWords.addByline(to, byline)
        FlatInFeaturesAnswerWords.addAllowedHeading(to, allowedHeading)
        FlatInFeaturesAnswerWords.addRefusedHeading(to, refusedHeading)
        FlatInFeaturesAnswerWords.addHeading(to, heading)
        FlatInFeaturesAnswerWords.addAnswer(to, answer)
        FlatInFeaturesAnswerWords.addMoment(to, moment)
        FlatInFeaturesAnswerWords.addFrom(to, itsFrom)
        FlatInFeaturesAnswerWords.addVerified(to, verified)
        FlatInFeaturesAnswerWords.addNotes(to, notes)
        FlatInFeaturesAnswerWords.addPermissions(to, permissions)
        return FlatInFeaturesAnswerWords.endInFeaturesAnswerWords(to)
    }

    fun inFeaturesAnswerFact(from: AnswerFactOfFeatures): Int {
        val label = all.sentences.inSentencesSentence(from.label)
        val value = all.sentences.inSentencesSentence(from.value)
        FlatInFeaturesAnswerFact.startInFeaturesAnswerFact(to)
        FlatInFeaturesAnswerFact.addLabel(to, label)
        FlatInFeaturesAnswerFact.addValue(to, value)
        return FlatInFeaturesAnswerFact.endInFeaturesAnswerFact(to)
    }

    fun inFeaturesFaceOf(from: FaceOfOfFeatures): Int {
        val fonso = text(from.fonso.text)
        val face = all.views.face(from.face)
        FlatInFeaturesFaceOf.startInFeaturesFaceOf(to)
        FlatInFeaturesFaceOf.addFonso(to, fonso)
        FlatInFeaturesFaceOf.addFace(to, face)
        return FlatInFeaturesFaceOf.endInFeaturesFaceOf(to)
    }

    fun inFeaturesHistoryTrouble(from: HistoryTroubleOfFeatures): Int {
        val computer = text(from.computer.text)
        val trouble = all.causes.inCausesTrouble(from.trouble)
        FlatInFeaturesHistoryTrouble.startInFeaturesHistoryTrouble(to)
        FlatInFeaturesHistoryTrouble.addAbout(to, from.about.ordinal)
        FlatInFeaturesHistoryTrouble.addComputer(to, computer)
        FlatInFeaturesHistoryTrouble.addTrouble(to, trouble)
        return FlatInFeaturesHistoryTrouble.endInFeaturesHistoryTrouble(to)
    }

    fun inFeaturesProfilePage(from: ProfilePageOfFeatures): Int {
        val its = all.profile.inProfilePage(from.its)
        val known = from.known?.let { all.profile.inProfileKnown(it) } ?: 0
        FlatInFeaturesProfilePage.startInFeaturesProfilePage(to)
        FlatInFeaturesProfilePage.addIts(to, its)
        FlatInFeaturesProfilePage.addKnown(to, known)
        return FlatInFeaturesProfilePage.endInFeaturesProfilePage(to)
    }

    fun inFeaturesReachPage(from: ReachPageOfFeatures): Int {
        val on = all.views.computerName(from.on)
        val at = inFeaturesReachAt(from.at)
        val its = all.reach.inReachPage(from.its)
        val service = from.service?.let { all.reach.inReachServicePage(it) } ?: 0
        val group = from.group?.let { all.reach.inReachGroupPage(it) } ?: 0
        FlatInFeaturesReachPage.startInFeaturesReachPage(to)
        FlatInFeaturesReachPage.addOn(to, on)
        FlatInFeaturesReachPage.addIsStarting(to, from.isStarting)
        FlatInFeaturesReachPage.addAt(to, at)
        FlatInFeaturesReachPage.addIts(to, its)
        FlatInFeaturesReachPage.addService(to, service)
        FlatInFeaturesReachPage.addGroup(to, group)
        return FlatInFeaturesReachPage.endInFeaturesReachPage(to)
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

    fun inFeaturesHiringPage(from: HiringPageOfFeatures): Int {
        val at = inFeaturesHiringAt(from.at)
        val hires = places(from.hires) { inFeaturesHireOf(it) }
        val faces = places(from.faces) { inFeaturesFaceOf(it) }
        val refused = from.refused?.let { all.causes.inCausesTrouble(it) } ?: 0
        FlatInFeaturesHiringPage.startInFeaturesHiringPage(to)
        FlatInFeaturesHiringPage.addAt(to, at)
        FlatInFeaturesHiringPage.addHires(to, hires)
        FlatInFeaturesHiringPage.addFaces(to, faces)
        FlatInFeaturesHiringPage.addRefused(to, refused)
        return FlatInFeaturesHiringPage.endInFeaturesHiringPage(to)
    }

    fun inFeaturesHiringAt(from: HiringAtOfFeatures): Int = when (from) {
        is HiringAtOfFeatures.Proposal -> {
            val proposal = inFeaturesProposalNow(from.proposal)
            FlatInFeaturesHiringAt.startInFeaturesHiringAt(to)
            FlatInFeaturesHiringAt.addVariant(to, FlatInFeaturesHiringAtVariant.Proposal)
            FlatInFeaturesHiringAt.addProposal(to, proposal)
            FlatInFeaturesHiringAt.endInFeaturesHiringAt(to)
        }
        is HiringAtOfFeatures.Form -> {
            val form = all.hiring.inHiringFormPage(from.form)
            val purposeForm = text(from.purposeForm)
            val place = inFeaturesPlaceRows(from.place)
            val picker = from.picker?.let { inFeaturesPickerPage(it) } ?: 0
            val creature = all.views.face(from.creature)
            val looks = from.looks?.let { inFeaturesLooksPage(it) } ?: 0
            val modelsTrouble = from.modelsTrouble?.let { all.causes.inCausesTrouble(it) } ?: 0
            val computer = from.computer?.let { text(it.text) } ?: 0
            val saved = bytes(from.saved.bytes)
            FlatInFeaturesHiringAt.startInFeaturesHiringAt(to)
            FlatInFeaturesHiringAt.addVariant(to, FlatInFeaturesHiringAtVariant.Form)
            FlatInFeaturesHiringAt.addForm(to, form)
            FlatInFeaturesHiringAt.addPurposeForm(to, purposeForm)
            FlatInFeaturesHiringAt.addPlace(to, place)
            FlatInFeaturesHiringAt.addPicker(to, picker)
            FlatInFeaturesHiringAt.addCreature(to, creature)
            FlatInFeaturesHiringAt.addLooks(to, looks)
            FlatInFeaturesHiringAt.addModels(to, from.models.ordinal)
            FlatInFeaturesHiringAt.addModelsTrouble(to, modelsTrouble)
            FlatInFeaturesHiringAt.addComputer(to, computer)
            FlatInFeaturesHiringAt.addSaved(to, saved)
            FlatInFeaturesHiringAt.endInFeaturesHiringAt(to)
        }
    }

    fun inFeaturesProposalNow(from: ProposalNowOfFeatures): Int = when (from) {
        is ProposalNowOfFeatures.Reading -> {
            FlatInFeaturesProposalNow.startInFeaturesProposalNow(to)
            FlatInFeaturesProposalNow.addVariant(to, FlatInFeaturesProposalNowVariant.Reading)
            FlatInFeaturesProposalNow.addNow(to, from.now.ordinal)
            FlatInFeaturesProposalNow.endInFeaturesProposalNow(to)
        }
        is ProposalNowOfFeatures.Over -> {
            val ended = all.hiring.inHiringEnded(from.ended)
            FlatInFeaturesProposalNow.startInFeaturesProposalNow(to)
            FlatInFeaturesProposalNow.addVariant(to, FlatInFeaturesProposalNowVariant.Over)
            FlatInFeaturesProposalNow.addEnded(to, ended)
            FlatInFeaturesProposalNow.endInFeaturesProposalNow(to)
        }
        is ProposalNowOfFeatures.Cannot -> {
            FlatInFeaturesProposalNow.startInFeaturesProposalNow(to)
            FlatInFeaturesProposalNow.addVariant(to, FlatInFeaturesProposalNowVariant.Cannot)
            FlatInFeaturesProposalNow.addWhy(to, from.why.ordinal)
            FlatInFeaturesProposalNow.endInFeaturesProposalNow(to)
        }
        ProposalNowOfFeatures.NotAHire -> {
            FlatInFeaturesProposalNow.startInFeaturesProposalNow(to)
            FlatInFeaturesProposalNow.addVariant(to, FlatInFeaturesProposalNowVariant.NotAHire)
            FlatInFeaturesProposalNow.endInFeaturesProposalNow(to)
        }
    }

    fun inFeaturesPlaceRows(from: PlaceRowsOfFeatures): Int {
        val workspace = from.workspace?.let { all.hiring.inHiringInWorkspace(it) } ?: 0
        val computers = places(from.computers) { inFeaturesComputerToPick(it) }
        val newProject = from.newProject?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val newWorkspace = from.newWorkspace?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val register = from.register?.let { inFeaturesRegisterWords(it) } ?: 0
        val projectNote = from.projectNote?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInFeaturesPlaceRows.startInFeaturesPlaceRows(to)
        FlatInFeaturesPlaceRows.addCanChange(to, from.canChange)
        FlatInFeaturesPlaceRows.addWorkspace(to, workspace)
        FlatInFeaturesPlaceRows.addShowsComputer(to, from.showsComputer)
        FlatInFeaturesPlaceRows.addComputers(to, computers)
        FlatInFeaturesPlaceRows.addNewProject(to, newProject)
        FlatInFeaturesPlaceRows.addNewWorkspace(to, newWorkspace)
        FlatInFeaturesPlaceRows.addRegister(to, register)
        FlatInFeaturesPlaceRows.addProjectNote(to, projectNote)
        return FlatInFeaturesPlaceRows.endInFeaturesPlaceRows(to)
    }

    fun inFeaturesComputerToPick(from: ComputerToPickOfFeatures): Int {
        val key = text(from.key.text)
        val name = all.views.computerName(from.name)
        FlatInFeaturesComputerToPick.startInFeaturesComputerToPick(to)
        FlatInFeaturesComputerToPick.addKey(to, key)
        FlatInFeaturesComputerToPick.addName(to, name)
        FlatInFeaturesComputerToPick.addIsChosen(to, from.isChosen)
        return FlatInFeaturesComputerToPick.endInFeaturesComputerToPick(to)
    }

    fun inFeaturesRegisterWords(from: RegisterWordsOfFeatures): Int = when (from) {
        is RegisterWordsOfFeatures.Making -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatInFeaturesRegisterWords.startInFeaturesRegisterWords(to)
            FlatInFeaturesRegisterWords.addVariant(to, FlatInFeaturesRegisterWordsVariant.Making)
            FlatInFeaturesRegisterWords.addSentence(to, sentence)
            FlatInFeaturesRegisterWords.endInFeaturesRegisterWords(to)
        }
        is RegisterWordsOfFeatures.TryAgain -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatInFeaturesRegisterWords.startInFeaturesRegisterWords(to)
            FlatInFeaturesRegisterWords.addVariant(to, FlatInFeaturesRegisterWordsVariant.TryAgain)
            FlatInFeaturesRegisterWords.addSentence(to, sentence)
            FlatInFeaturesRegisterWords.endInFeaturesRegisterWords(to)
        }
        is RegisterWordsOfFeatures.AtProject -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatInFeaturesRegisterWords.startInFeaturesRegisterWords(to)
            FlatInFeaturesRegisterWords.addVariant(to, FlatInFeaturesRegisterWordsVariant.AtProject)
            FlatInFeaturesRegisterWords.addSentence(to, sentence)
            FlatInFeaturesRegisterWords.endInFeaturesRegisterWords(to)
        }
        is RegisterWordsOfFeatures.AtWorkspace -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatInFeaturesRegisterWords.startInFeaturesRegisterWords(to)
            FlatInFeaturesRegisterWords.addVariant(to, FlatInFeaturesRegisterWordsVariant.AtWorkspace)
            FlatInFeaturesRegisterWords.addSentence(to, sentence)
            FlatInFeaturesRegisterWords.endInFeaturesRegisterWords(to)
        }
        is RegisterWordsOfFeatures.NotVerified -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatInFeaturesRegisterWords.startInFeaturesRegisterWords(to)
            FlatInFeaturesRegisterWords.addVariant(to, FlatInFeaturesRegisterWordsVariant.NotVerified)
            FlatInFeaturesRegisterWords.addSentence(to, sentence)
            FlatInFeaturesRegisterWords.endInFeaturesRegisterWords(to)
        }
        RegisterWordsOfFeatures.NotSent -> {
            FlatInFeaturesRegisterWords.startInFeaturesRegisterWords(to)
            FlatInFeaturesRegisterWords.addVariant(to, FlatInFeaturesRegisterWordsVariant.NotSent)
            FlatInFeaturesRegisterWords.endInFeaturesRegisterWords(to)
        }
        is RegisterWordsOfFeatures.Refused -> {
            val code = text(from.code)
            val trouble = from.trouble?.let { all.causes.inCausesTrouble(it) } ?: 0
            FlatInFeaturesRegisterWords.startInFeaturesRegisterWords(to)
            FlatInFeaturesRegisterWords.addVariant(to, FlatInFeaturesRegisterWordsVariant.Refused)
            FlatInFeaturesRegisterWords.addCode(to, code)
            FlatInFeaturesRegisterWords.addTrouble(to, trouble)
            FlatInFeaturesRegisterWords.endInFeaturesRegisterWords(to)
        }
        is RegisterWordsOfFeatures.Made -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatInFeaturesRegisterWords.startInFeaturesRegisterWords(to)
            FlatInFeaturesRegisterWords.addVariant(to, FlatInFeaturesRegisterWordsVariant.Made)
            FlatInFeaturesRegisterWords.addSentence(to, sentence)
            FlatInFeaturesRegisterWords.endInFeaturesRegisterWords(to)
        }
    }

    fun inFeaturesPickerPage(from: PickerPageOfFeatures): Int {
        val typed = text(from.typed)
        val hint = all.sentences.inSentencesSentence(from.hint)
        val line = from.line?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val sections = places(from.sections) { inFeaturesPickerSection(it) }
        val computers = places(from.computers) { inFeaturesComputerOfPlaces(it) }
        FlatInFeaturesPickerPage.startInFeaturesPickerPage(to)
        FlatInFeaturesPickerPage.addPicker(to, from.picker.ordinal)
        FlatInFeaturesPickerPage.addTyped(to, typed)
        FlatInFeaturesPickerPage.addHint(to, hint)
        FlatInFeaturesPickerPage.addLine(to, line)
        FlatInFeaturesPickerPage.addSections(to, sections)
        FlatInFeaturesPickerPage.addComputers(to, computers)
        return FlatInFeaturesPickerPage.endInFeaturesPickerPage(to)
    }

    fun inFeaturesPickerSection(from: PickerSectionOfFeatures): Int {
        val title = from.title?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val rows = places(from.rows) { inFeaturesPickerRow(it) }
        FlatInFeaturesPickerSection.startInFeaturesPickerSection(to)
        FlatInFeaturesPickerSection.addTitle(to, title)
        FlatInFeaturesPickerSection.addRows(to, rows)
        return FlatInFeaturesPickerSection.endInFeaturesPickerSection(to)
    }

    fun inFeaturesPickerRow(from: PickerRowOfFeatures): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val detail = from.detail?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val picks = inFeaturesPicks(from.picks)
        val head = from.head?.let { text(it.text) } ?: 0
        FlatInFeaturesPickerRow.startInFeaturesPickerRow(to)
        FlatInFeaturesPickerRow.addTitle(to, title)
        FlatInFeaturesPickerRow.addDetail(to, detail)
        FlatInFeaturesPickerRow.addShowsDetail(to, from.showsDetail)
        FlatInFeaturesPickerRow.addIsChosen(to, from.isChosen)
        FlatInFeaturesPickerRow.addPicks(to, picks)
        FlatInFeaturesPickerRow.addHead(to, head)
        return FlatInFeaturesPickerRow.endInFeaturesPickerRow(to)
    }

    fun inFeaturesPicks(from: PicksOfFeatures): Int = when (from) {
        is PicksOfFeatures.Project -> {
            val id = text(from.id)
            FlatInFeaturesPicks.startInFeaturesPicks(to)
            FlatInFeaturesPicks.addVariant(to, FlatInFeaturesPicksVariant.Project)
            FlatInFeaturesPicks.addId(to, id)
            FlatInFeaturesPicks.endInFeaturesPicks(to)
        }
        is PicksOfFeatures.Workspace -> {
            val workspaceId = from.id?.let { text(it) } ?: 0
            FlatInFeaturesPicks.startInFeaturesPicks(to)
            FlatInFeaturesPicks.addVariant(to, FlatInFeaturesPicksVariant.Workspace)
            FlatInFeaturesPicks.addWorkspaceId(to, workspaceId)
            FlatInFeaturesPicks.endInFeaturesPicks(to)
        }
        is PicksOfFeatures.WorkspaceHead -> {
            val id = text(from.id)
            FlatInFeaturesPicks.startInFeaturesPicks(to)
            FlatInFeaturesPicks.addVariant(to, FlatInFeaturesPicksVariant.WorkspaceHead)
            FlatInFeaturesPicks.addId(to, id)
            FlatInFeaturesPicks.endInFeaturesPicks(to)
        }
        PicksOfFeatures.Name -> {
            FlatInFeaturesPicks.startInFeaturesPicks(to)
            FlatInFeaturesPicks.addVariant(to, FlatInFeaturesPicksVariant.Name)
            FlatInFeaturesPicks.endInFeaturesPicks(to)
        }
        is PicksOfFeatures.Make -> {
            val value = inFeaturesPlaceToMake(from.value)
            FlatInFeaturesPicks.startInFeaturesPicks(to)
            FlatInFeaturesPicks.addVariant(to, FlatInFeaturesPicksVariant.Make)
            FlatInFeaturesPicks.addValue(to, value)
            FlatInFeaturesPicks.endInFeaturesPicks(to)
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

    fun inFeaturesComputerOfPlaces(from: ComputerOfPlacesOfFeatures): Int {
        val key = text(from.key.text)
        val name = all.views.computerName(from.name)
        FlatInFeaturesComputerOfPlaces.startInFeaturesComputerOfPlaces(to)
        FlatInFeaturesComputerOfPlaces.addKey(to, key)
        FlatInFeaturesComputerOfPlaces.addName(to, name)
        FlatInFeaturesComputerOfPlaces.addRead(to, from.read.ordinal)
        FlatInFeaturesComputerOfPlaces.addCannotHire(to, from.cannotHire)
        return FlatInFeaturesComputerOfPlaces.endInFeaturesComputerOfPlaces(to)
    }

    fun inFeaturesLooksPage(from: LooksPageOfFeatures): Int {
        val creature = all.views.face(from.creature)
        val kinds = places(from.kinds) { inFeaturesLookRow(it) }
        FlatInFeaturesLooksPage.startInFeaturesLooksPage(to)
        FlatInFeaturesLooksPage.addCreature(to, creature)
        FlatInFeaturesLooksPage.addKinds(to, kinds)
        return FlatInFeaturesLooksPage.endInFeaturesLooksPage(to)
    }

    fun inFeaturesLookRow(from: LookRowOfFeatures): Int {
        val kind = text(from.kind)
        val of = text(from.of)
        val creature = all.views.face(from.creature)
        FlatInFeaturesLookRow.startInFeaturesLookRow(to)
        FlatInFeaturesLookRow.addKind(to, kind)
        FlatInFeaturesLookRow.addOf(to, of)
        FlatInFeaturesLookRow.addCreature(to, creature)
        FlatInFeaturesLookRow.addIsChosen(to, from.isChosen)
        return FlatInFeaturesLookRow.endInFeaturesLookRow(to)
    }

    fun inFeaturesHireOf(from: HireOfOfFeatures): Int {
        val key = text(from.key)
        val on = all.views.computerName(from.on)
        val page = all.hiring.inHiringHirePage(from.page)
        FlatInFeaturesHireOf.startInFeaturesHireOf(to)
        FlatInFeaturesHireOf.addKey(to, key)
        FlatInFeaturesHireOf.addOn(to, on)
        FlatInFeaturesHireOf.addPage(to, page)
        return FlatInFeaturesHireOf.endInFeaturesHireOf(to)
    }

    fun inFeaturesSetupPage(from: SetupPageOfFeatures): Int {
        val name = from.name?.let { text(it) } ?: 0
        val face = all.views.face(from.face)
        val on = from.on?.let { all.views.computerName(it) } ?: 0
        val its = from.its?.let { all.setup.inSetupPage(it) } ?: 0
        val faces = places(from.faces) { inFeaturesFaceOf(it) }
        val models = places(from.models) { inFeaturesNameOfModel(it) }
        val modelsTrouble = from.modelsTrouble?.let { all.causes.inCausesTrouble(it) } ?: 0
        val refused = places(from.refused) { inFeaturesSetupRefused(it) }
        val stoppedExplanation = from.stoppedExplanation?.let { all.setup.inSetupMoveExplanation(it) } ?: 0
        FlatInFeaturesSetupPage.startInFeaturesSetupPage(to)
        FlatInFeaturesSetupPage.addPlace(to, from.place.ordinal)
        FlatInFeaturesSetupPage.addName(to, name)
        FlatInFeaturesSetupPage.addFace(to, face)
        FlatInFeaturesSetupPage.addOn(to, on)
        FlatInFeaturesSetupPage.addIsStarting(to, from.isStarting)
        FlatInFeaturesSetupPage.addIts(to, its)
        FlatInFeaturesSetupPage.addFaces(to, faces)
        FlatInFeaturesSetupPage.addModels(to, models)
        FlatInFeaturesSetupPage.addModelsTrouble(to, modelsTrouble)
        FlatInFeaturesSetupPage.addRefused(to, refused)
        FlatInFeaturesSetupPage.addStoppedExplanation(to, stoppedExplanation)
        return FlatInFeaturesSetupPage.endInFeaturesSetupPage(to)
    }

    fun inFeaturesNameOfModel(from: NameOfModelOfFeatures): Int {
        val id = text(from.id)
        val name = text(from.name)
        FlatInFeaturesNameOfModel.startInFeaturesNameOfModel(to)
        FlatInFeaturesNameOfModel.addId(to, id)
        FlatInFeaturesNameOfModel.addName(to, name)
        return FlatInFeaturesNameOfModel.endInFeaturesNameOfModel(to)
    }

    fun inFeaturesSetupRefused(from: SetupRefusedOfFeatures): Int {
        val trouble = all.causes.inCausesTrouble(from.trouble)
        FlatInFeaturesSetupRefused.startInFeaturesSetupRefused(to)
        FlatInFeaturesSetupRefused.addOf(to, from.of.ordinal)
        FlatInFeaturesSetupRefused.addTrouble(to, trouble)
        return FlatInFeaturesSetupRefused.endInFeaturesSetupRefused(to)
    }

    fun inFeaturesJourneyPage(from: JourneyPageOfFeatures): Int {
        val name = from.name?.let { text(it) } ?: 0
        val its = all.journey.inJourneyPage(from.its)
        val stoppedExplanation = from.stoppedExplanation?.let { all.causes.inCausesTrouble(it) } ?: 0
        FlatInFeaturesJourneyPage.startInFeaturesJourneyPage(to)
        FlatInFeaturesJourneyPage.addName(to, name)
        FlatInFeaturesJourneyPage.addIts(to, its)
        FlatInFeaturesJourneyPage.addStoppedExplanation(to, stoppedExplanation)
        return FlatInFeaturesJourneyPage.endInFeaturesJourneyPage(to)
    }

    fun inFeaturesAutomationsPage(from: AutomationsPageOfFeatures): Int {
        val view = all.automations.inAutomationsView(from.view)
        val lines = places(from.lines) { all.automations.inAutomationsLine(it) }
        val facts = all.automations.inAutomationsFacts(from.facts)
        val sheet = from.sheet?.let { all.automations.inAutomationsSheet(it) } ?: 0
        val standingExplanation = from.standingExplanation?.let { all.causes.inCausesTrouble(it) } ?: 0
        val detailsExplanation = from.detailsExplanation?.let { all.causes.inCausesTrouble(it) } ?: 0
        val runExplanations = places(from.runExplanations) { inFeaturesRunExplanation(it) }
        val changeExplanations = places(from.changeExplanations) { inFeaturesAutomationRefusal(it) }
        val fonsos = places(from.fonsos) { all.feature.fonso(it) }
        val workspaces = places(from.workspaces) { inFeaturesInFilter(it) }
        val reviews = places(from.reviews) { inFeaturesReviewPage(it) }
        val held = places(from.held) { inFeaturesHeldAutomation(it) }
        val rowExplanations = places(from.rowExplanations) { inFeaturesRowExplanation(it) }
        FlatInFeaturesAutomationsPage.startInFeaturesAutomationsPage(to)
        FlatInFeaturesAutomationsPage.addView(to, view)
        FlatInFeaturesAutomationsPage.addLines(to, lines)
        FlatInFeaturesAutomationsPage.addFacts(to, facts)
        FlatInFeaturesAutomationsPage.addSheet(to, sheet)
        FlatInFeaturesAutomationsPage.addStandingExplanation(to, standingExplanation)
        FlatInFeaturesAutomationsPage.addDetailsExplanation(to, detailsExplanation)
        FlatInFeaturesAutomationsPage.addRunExplanations(to, runExplanations)
        FlatInFeaturesAutomationsPage.addChangeExplanations(to, changeExplanations)
        FlatInFeaturesAutomationsPage.addLongestSearch(to, from.longestSearch)
        FlatInFeaturesAutomationsPage.addFonsos(to, fonsos)
        FlatInFeaturesAutomationsPage.addWorkspaces(to, workspaces)
        FlatInFeaturesAutomationsPage.addReviews(to, reviews)
        FlatInFeaturesAutomationsPage.addHeld(to, held)
        FlatInFeaturesAutomationsPage.addRowExplanations(to, rowExplanations)
        return FlatInFeaturesAutomationsPage.endInFeaturesAutomationsPage(to)
    }

    fun inFeaturesRunExplanation(from: RunExplanationOfFeatures): Int {
        val id = text(from.id)
        val trouble = all.causes.inCausesTrouble(from.trouble)
        FlatInFeaturesRunExplanation.startInFeaturesRunExplanation(to)
        FlatInFeaturesRunExplanation.addId(to, id)
        FlatInFeaturesRunExplanation.addTrouble(to, trouble)
        return FlatInFeaturesRunExplanation.endInFeaturesRunExplanation(to)
    }

    fun inFeaturesAutomationRefusal(from: AutomationRefusalOfFeatures): Int {
        val key = all.automations.inAutomationsAutomationKey(from.key)
        val trouble = all.causes.inCausesTrouble(from.trouble)
        val approval = from.approval?.let { text(it.text) } ?: 0
        FlatInFeaturesAutomationRefusal.startInFeaturesAutomationRefusal(to)
        FlatInFeaturesAutomationRefusal.addKey(to, key)
        FlatInFeaturesAutomationRefusal.addTrouble(to, trouble)
        FlatInFeaturesAutomationRefusal.addApproval(to, approval)
        return FlatInFeaturesAutomationRefusal.endInFeaturesAutomationRefusal(to)
    }

    fun inFeaturesInFilter(from: InFilterOfFeatures): Int {
        val id = text(from.id)
        val name = text(from.name)
        FlatInFeaturesInFilter.startInFeaturesInFilter(to)
        FlatInFeaturesInFilter.addId(to, id)
        FlatInFeaturesInFilter.addName(to, name)
        return FlatInFeaturesInFilter.endInFeaturesInFilter(to)
    }

    fun inFeaturesReviewPage(from: ReviewPageOfFeatures): Int {
        val computer = text(from.computer.text)
        val notice = from.notice?.let { inFeaturesReviewNotice(it) } ?: 0
        val card = from.card?.let { inFeaturesReviewCard(it) } ?: 0
        FlatInFeaturesReviewPage.startInFeaturesReviewPage(to)
        FlatInFeaturesReviewPage.addComputer(to, computer)
        from.seen?.let { present { FlatInFeaturesReviewPage.addSeen(to, it) } }
        FlatInFeaturesReviewPage.addNotice(to, notice)
        FlatInFeaturesReviewPage.addCard(to, card)
        return FlatInFeaturesReviewPage.endInFeaturesReviewPage(to)
    }

    fun inFeaturesReviewNotice(from: ReviewNoticeOfFeatures): Int {
        val text = all.sentences.inSentencesSentence(from.text)
        val causes = places(from.causes) { all.causes.inCausesTrouble(it) }
        val checkAgain = from.checkAgain?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInFeaturesReviewNotice.startInFeaturesReviewNotice(to)
        FlatInFeaturesReviewNotice.addKind(to, from.kind.ordinal)
        FlatInFeaturesReviewNotice.addText(to, text)
        FlatInFeaturesReviewNotice.addCauses(to, causes)
        FlatInFeaturesReviewNotice.addCheckAgain(to, checkAgain)
        return FlatInFeaturesReviewNotice.endInFeaturesReviewNotice(to)
    }

    fun inFeaturesReviewCard(from: ReviewCardOfFeatures): Int {
        val heading = all.sentences.inSentencesSentence(from.heading)
        val intro = from.intro?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val canGoOn = inFeaturesReviewLink(from.canGoOn)
        val reminders = inFeaturesReviewLink(from.reminders)
        val buttons = places(from.buttons) { inFeaturesReviewButton(it) }
        val advice = from.advice?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val detail = from.detail?.let { inFeaturesReviewDetail(it) } ?: 0
        FlatInFeaturesReviewCard.startInFeaturesReviewCard(to)
        FlatInFeaturesReviewCard.addHeading(to, heading)
        FlatInFeaturesReviewCard.addIntro(to, intro)
        FlatInFeaturesReviewCard.addCanGoOn(to, canGoOn)
        FlatInFeaturesReviewCard.addReminders(to, reminders)
        FlatInFeaturesReviewCard.addCanOpen(to, from.canOpen)
        FlatInFeaturesReviewCard.addButtons(to, buttons)
        FlatInFeaturesReviewCard.addCanPress(to, from.canPress)
        from.sending?.let { present { FlatInFeaturesReviewCard.addSending(to, it.ordinal) } }
        FlatInFeaturesReviewCard.addAdvice(to, advice)
        FlatInFeaturesReviewCard.addDetail(to, detail)
        return FlatInFeaturesReviewCard.endInFeaturesReviewCard(to)
    }

    fun inFeaturesReviewLink(from: ReviewLinkOfFeatures): Int {
        val label = all.sentences.inSentencesSentence(from.label)
        FlatInFeaturesReviewLink.startInFeaturesReviewLink(to)
        FlatInFeaturesReviewLink.addLabel(to, label)
        FlatInFeaturesReviewLink.addCount(to, from.count)
        return FlatInFeaturesReviewLink.endInFeaturesReviewLink(to)
    }

    fun inFeaturesReviewButton(from: ReviewButtonOfFeatures): Int {
        val label = all.sentences.inSentencesSentence(from.label)
        FlatInFeaturesReviewButton.startInFeaturesReviewButton(to)
        FlatInFeaturesReviewButton.addLabel(to, label)
        FlatInFeaturesReviewButton.addAction(to, from.action.ordinal)
        return FlatInFeaturesReviewButton.endInFeaturesReviewButton(to)
    }

    fun inFeaturesReviewDetail(from: ReviewDetailOfFeatures): Int = when (from) {
        is ReviewDetailOfFeatures.CanGoOn -> {
            val title = all.sentences.inSentencesSentence(from.title)
            val intro = all.sentences.inSentencesSentence(from.intro)
            val rows = places(from.rows) { all.automations.inAutomationsCard(it) }
            val incomplete = from.incomplete?.let { all.sentences.inSentencesSentence(it) } ?: 0
            FlatInFeaturesReviewDetail.startInFeaturesReviewDetail(to)
            FlatInFeaturesReviewDetail.addVariant(to, FlatInFeaturesReviewDetailVariant.CanGoOn)
            FlatInFeaturesReviewDetail.addTitle(to, title)
            FlatInFeaturesReviewDetail.addIntro(to, intro)
            FlatInFeaturesReviewDetail.addRows(to, rows)
            FlatInFeaturesReviewDetail.addIncomplete(to, incomplete)
            FlatInFeaturesReviewDetail.endInFeaturesReviewDetail(to)
        }
        is ReviewDetailOfFeatures.Reminders -> {
            val title = all.sentences.inSentencesSentence(from.title)
            val intro = all.sentences.inSentencesSentence(from.intro)
            val remindersRows = places(from.rows) { inFeaturesReviewReminder(it) }
            val incomplete = from.incomplete?.let { all.sentences.inSentencesSentence(it) } ?: 0
            FlatInFeaturesReviewDetail.startInFeaturesReviewDetail(to)
            FlatInFeaturesReviewDetail.addVariant(to, FlatInFeaturesReviewDetailVariant.Reminders)
            FlatInFeaturesReviewDetail.addTitle(to, title)
            FlatInFeaturesReviewDetail.addIntro(to, intro)
            FlatInFeaturesReviewDetail.addRemindersRows(to, remindersRows)
            FlatInFeaturesReviewDetail.addIsReading(to, from.isReading)
            FlatInFeaturesReviewDetail.addCanReadMore(to, from.canReadMore)
            FlatInFeaturesReviewDetail.addIncomplete(to, incomplete)
            FlatInFeaturesReviewDetail.endInFeaturesReviewDetail(to)
        }
    }

    fun inFeaturesReviewReminder(from: ReviewReminderOfFeatures): Int {
        val fonso = from.fonso?.let { text(it.text) } ?: 0
        val heading = from.heading?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val text = from.text?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val outcome = all.sentences.inSentencesSentence(from.outcome)
        FlatInFeaturesReviewReminder.startInFeaturesReviewReminder(to)
        FlatInFeaturesReviewReminder.addFonso(to, fonso)
        FlatInFeaturesReviewReminder.addHeading(to, heading)
        FlatInFeaturesReviewReminder.addText(to, text)
        FlatInFeaturesReviewReminder.addOutcome(to, outcome)
        return FlatInFeaturesReviewReminder.endInFeaturesReviewReminder(to)
    }

    fun inFeaturesHeldAutomation(from: HeldAutomationOfFeatures): Int {
        val key = all.automations.inAutomationsAutomationKey(from.key)
        val label = all.sentences.inSentencesSentence(from.label)
        val causes = places(from.causes) { all.causes.inCausesTrouble(it) }
        FlatInFeaturesHeldAutomation.startInFeaturesHeldAutomation(to)
        FlatInFeaturesHeldAutomation.addKey(to, key)
        FlatInFeaturesHeldAutomation.addLabel(to, label)
        FlatInFeaturesHeldAutomation.addCauses(to, causes)
        FlatInFeaturesHeldAutomation.addIsOnCard(to, from.isOnCard)
        return FlatInFeaturesHeldAutomation.endInFeaturesHeldAutomation(to)
    }

    fun inFeaturesRowExplanation(from: RowExplanationOfFeatures): Int {
        val key = all.automations.inAutomationsAutomationKey(from.key)
        val trouble = all.causes.inCausesTrouble(from.trouble)
        FlatInFeaturesRowExplanation.startInFeaturesRowExplanation(to)
        FlatInFeaturesRowExplanation.addKey(to, key)
        FlatInFeaturesRowExplanation.addTrouble(to, trouble)
        return FlatInFeaturesRowExplanation.endInFeaturesRowExplanation(to)
    }

    fun inFeaturesProjectPage(from: ProjectPageOfFeatures): Int {
        val page = all.project.inProjectPage(from.page)
        val mark = from.mark?.let { text(it) } ?: 0
        val fonsos = places(from.fonsos) { all.feature.fonso(it) }
        val words = inFeaturesProjectWords(from.words)
        FlatInFeaturesProjectPage.startInFeaturesProjectPage(to)
        FlatInFeaturesProjectPage.addPage(to, page)
        FlatInFeaturesProjectPage.addMark(to, mark)
        FlatInFeaturesProjectPage.addFonsos(to, fonsos)
        FlatInFeaturesProjectPage.addWords(to, words)
        return FlatInFeaturesProjectPage.endInFeaturesProjectPage(to)
    }

    fun inFeaturesProjectWords(from: ProjectWordsOfFeatures): Int {
        val page = all.packagewords.inPackagewordsProjectSays(from.page)
        val kinds = from.kinds?.let { all.packagewords.inPackagewordsListSays(it) } ?: 0
        val packs = from.packs?.let { all.packagewords.inPackagewordsListSays(it) } ?: 0
        val sheet = from.sheet?.let { all.packagewords.inPackagewordsSheetSays(it) } ?: 0
        val roles = places(from.roles) { pairOfFonsoIdAndInSentencesSentence(it) }
        FlatInFeaturesProjectWords.startInFeaturesProjectWords(to)
        FlatInFeaturesProjectWords.addPage(to, page)
        FlatInFeaturesProjectWords.addKinds(to, kinds)
        FlatInFeaturesProjectWords.addPacks(to, packs)
        FlatInFeaturesProjectWords.addSheet(to, sheet)
        FlatInFeaturesProjectWords.addRoles(to, roles)
        return FlatInFeaturesProjectWords.endInFeaturesProjectWords(to)
    }

    fun inFeaturesMakeupPage(from: MakeupPageOfFeatures): Int {
        val fonso = inFeaturesWhom(from.fonso)
        val persona = from.persona?.let { all.wire.personaInfo(it) } ?: 0
        val personaChange = from.personaChange?.let { all.makeup.inMakeupPersonaChange(it) } ?: 0
        val computer = from.computer?.let { inFeaturesMadeOn(it) } ?: 0
        val summary = from.summary?.let { all.makeup.inMakeupSummary(it) } ?: 0
        val frame = from.frame?.let { all.makeup.inMakeupFrame(it) } ?: 0
        val rows = from.rows?.let { all.makeup.inMakeupPage(it) } ?: 0
        val tool = from.tool?.let { inFeaturesOpenTool(it) } ?: 0
        val bar = from.bar?.let { all.makeup.inMakeupBar(it) } ?: 0
        val sheet = from.sheet?.let { all.makeup.inMakeupSignSheet(it) } ?: 0
        val cannotSign = from.cannotSign?.let { all.approval.inApprovalNotHere(it) } ?: 0
        val running = places(from.running) { all.automations.inAutomationsCard(it) }
        val owners = places(from.owners) { inFeaturesWhom(it) }
        val refused = places(from.refused) { inFeaturesMakeupRefused(it) }
        val draft = from.draft?.let { bytes(it) } ?: 0
        FlatInFeaturesMakeupPage.startInFeaturesMakeupPage(to)
        FlatInFeaturesMakeupPage.addFonso(to, fonso)
        FlatInFeaturesMakeupPage.addPersona(to, persona)
        FlatInFeaturesMakeupPage.addPersonaChange(to, personaChange)
        FlatInFeaturesMakeupPage.addComputer(to, computer)
        FlatInFeaturesMakeupPage.addSummary(to, summary)
        FlatInFeaturesMakeupPage.addFrame(to, frame)
        FlatInFeaturesMakeupPage.addRows(to, rows)
        FlatInFeaturesMakeupPage.addTool(to, tool)
        FlatInFeaturesMakeupPage.addBar(to, bar)
        FlatInFeaturesMakeupPage.addSheet(to, sheet)
        FlatInFeaturesMakeupPage.addCannotSign(to, cannotSign)
        FlatInFeaturesMakeupPage.addRunning(to, running)
        FlatInFeaturesMakeupPage.addOwners(to, owners)
        FlatInFeaturesMakeupPage.addRefused(to, refused)
        FlatInFeaturesMakeupPage.addDraft(to, draft)
        return FlatInFeaturesMakeupPage.endInFeaturesMakeupPage(to)
    }

    fun inFeaturesWhom(from: WhomOfFeatures): Int {
        val id = text(from.id.text)
        val name = from.name?.let { text(it) } ?: 0
        val face = all.views.face(from.face)
        FlatInFeaturesWhom.startInFeaturesWhom(to)
        FlatInFeaturesWhom.addId(to, id)
        FlatInFeaturesWhom.addName(to, name)
        FlatInFeaturesWhom.addFace(to, face)
        return FlatInFeaturesWhom.endInFeaturesWhom(to)
    }

    fun inFeaturesMadeOn(from: MadeOnOfFeatures): Int {
        val name = all.views.computerName(from.name)
        val reach = all.views.reach(from.reach)
        FlatInFeaturesMadeOn.startInFeaturesMadeOn(to)
        FlatInFeaturesMadeOn.addName(to, name)
        FlatInFeaturesMadeOn.addReach(to, reach)
        return FlatInFeaturesMadeOn.endInFeaturesMadeOn(to)
    }

    fun inFeaturesOpenTool(from: OpenToolOfFeatures): Int {
        val tag = text(from.tag)
        val page = from.page?.let { all.makeup.inMakeupToolPage(it) } ?: 0
        FlatInFeaturesOpenTool.startInFeaturesOpenTool(to)
        FlatInFeaturesOpenTool.addTag(to, tag)
        FlatInFeaturesOpenTool.addPage(to, page)
        return FlatInFeaturesOpenTool.endInFeaturesOpenTool(to)
    }

    fun inFeaturesMakeupRefused(from: MakeupRefusedOfFeatures): Int {
        val at = all.makeup.inMakeupRefusedAt(from.at)
        val trouble = all.causes.inCausesTrouble(from.trouble)
        FlatInFeaturesMakeupRefused.startInFeaturesMakeupRefused(to)
        FlatInFeaturesMakeupRefused.addAt(to, at)
        FlatInFeaturesMakeupRefused.addTrouble(to, trouble)
        return FlatInFeaturesMakeupRefused.endInFeaturesMakeupRefused(to)
    }

    fun inFeaturesMakeupPreviewPage(from: MakeupPreviewPageOfFeatures): Int {
        val computer = from.computer?.let { all.views.computerName(it) } ?: 0
        val persona = from.persona?.let { all.wire.personaInfo(it) } ?: 0
        val rows = from.rows?.let { all.makeup.inMakeupPage(it) } ?: 0
        FlatInFeaturesMakeupPreviewPage.startInFeaturesMakeupPreviewPage(to)
        FlatInFeaturesMakeupPreviewPage.addComputer(to, computer)
        FlatInFeaturesMakeupPreviewPage.addPersona(to, persona)
        FlatInFeaturesMakeupPreviewPage.addTab(to, from.tab.ordinal)
        FlatInFeaturesMakeupPreviewPage.addState(to, from.state.ordinal)
        FlatInFeaturesMakeupPreviewPage.addRows(to, rows)
        return FlatInFeaturesMakeupPreviewPage.endInFeaturesMakeupPreviewPage(to)
    }

    fun inFeaturesContextPage(from: ContextPageOfFeatures): Int {
        val fonso = inFeaturesContextOf(from.fonso)
        val on = from.on?.let { inFeaturesContextOn(it) } ?: 0
        val shown = inFeaturesContextShown(from.shown)
        FlatInFeaturesContextPage.startInFeaturesContextPage(to)
        FlatInFeaturesContextPage.addFonso(to, fonso)
        FlatInFeaturesContextPage.addOn(to, on)
        FlatInFeaturesContextPage.addIsStarting(to, from.isStarting)
        FlatInFeaturesContextPage.addShown(to, shown)
        return FlatInFeaturesContextPage.endInFeaturesContextPage(to)
    }

    fun inFeaturesContextOf(from: ContextOfOfFeatures): Int {
        val id = text(from.id.text)
        val name = from.name?.let { text(it) } ?: 0
        val face = all.views.face(from.face)
        FlatInFeaturesContextOf.startInFeaturesContextOf(to)
        FlatInFeaturesContextOf.addId(to, id)
        FlatInFeaturesContextOf.addName(to, name)
        FlatInFeaturesContextOf.addFace(to, face)
        return FlatInFeaturesContextOf.endInFeaturesContextOf(to)
    }

    fun inFeaturesContextOn(from: ContextOnOfFeatures): Int {
        val name = all.views.computerName(from.name)
        val reach = all.views.reach(from.reach)
        FlatInFeaturesContextOn.startInFeaturesContextOn(to)
        FlatInFeaturesContextOn.addName(to, name)
        FlatInFeaturesContextOn.addReach(to, reach)
        return FlatInFeaturesContextOn.endInFeaturesContextOn(to)
    }

    fun inFeaturesContextShown(from: ContextShownOfFeatures): Int = when (from) {
        is ContextShownOfFeatures.Tab -> {
            val contextTab = inFeaturesContextTab(from.contextTab)
            FlatInFeaturesContextShown.startInFeaturesContextShown(to)
            FlatInFeaturesContextShown.addVariant(to, FlatInFeaturesContextShownVariant.Tab)
            FlatInFeaturesContextShown.addContextTab(to, contextTab)
            FlatInFeaturesContextShown.endInFeaturesContextShown(to)
        }
        is ContextShownOfFeatures.Panel -> {
            val panelFills = all.context.inContextPanelFills(from.panelFills)
            FlatInFeaturesContextShown.startInFeaturesContextShown(to)
            FlatInFeaturesContextShown.addVariant(to, FlatInFeaturesContextShownVariant.Panel)
            FlatInFeaturesContextShown.addPanelFills(to, panelFills)
            FlatInFeaturesContextShown.endInFeaturesContextShown(to)
        }
    }

    fun inFeaturesContextTab(from: ContextTabOfFeatures): Int {
        val steps = places(from.steps) { inFeaturesStepsPiece(it) }
        val facts = all.context.inContextFacts(from.facts)
        val summaryTrouble = from.summaryTrouble?.let { all.causes.inCausesTrouble(it) } ?: 0
        FlatInFeaturesContextTab.startInFeaturesContextTab(to)
        FlatInFeaturesContextTab.addSteps(to, steps)
        FlatInFeaturesContextTab.addFacts(to, facts)
        FlatInFeaturesContextTab.addSummaryTrouble(to, summaryTrouble)
        from.heardAt?.let { present { FlatInFeaturesContextTab.addHeardAt(to, it) } }
        return FlatInFeaturesContextTab.endInFeaturesContextTab(to)
    }

    fun inFeaturesStepsPiece(from: StepsPieceOfFeatures): Int {
        val steps = places(from.steps) { all.context.inContextStepRow(it) }
        FlatInFeaturesStepsPiece.startInFeaturesStepsPiece(to)
        FlatInFeaturesStepsPiece.addSteps(to, steps)
        return FlatInFeaturesStepsPiece.endInFeaturesStepsPiece(to)
    }

    fun inFeaturesNoticesPage(from: NoticesPageOfFeatures): Int {
        val its = all.notices.inNoticesPage(from.its)
        val faces = places(from.faces) { inFeaturesFaceOf(it) }
        FlatInFeaturesNoticesPage.startInFeaturesNoticesPage(to)
        FlatInFeaturesNoticesPage.addIts(to, its)
        FlatInFeaturesNoticesPage.addFaces(to, faces)
        return FlatInFeaturesNoticesPage.endInFeaturesNoticesPage(to)
    }

    fun inFeaturesQuotasPage(from: QuotasPageOfFeatures): Int {
        val list = all.quotas.inQuotasPage(from.list)
        val open = from.open?.let { inFeaturesOpenAccount(it) } ?: 0
        val computers = places(from.computers) { inFeaturesQuotasComputer(it) }
        FlatInFeaturesQuotasPage.startInFeaturesQuotasPage(to)
        FlatInFeaturesQuotasPage.addList(to, list)
        FlatInFeaturesQuotasPage.addOpen(to, open)
        FlatInFeaturesQuotasPage.addComputers(to, computers)
        return FlatInFeaturesQuotasPage.endInFeaturesQuotasPage(to)
    }

    fun inFeaturesOpenAccount(from: OpenAccountOfFeatures): Int {
        val key = all.quotas.inQuotasAccountKey(from.key)
        val page = from.page?.let { all.quotas.inQuotasAccountPage(it) } ?: 0
        FlatInFeaturesOpenAccount.startInFeaturesOpenAccount(to)
        FlatInFeaturesOpenAccount.addKey(to, key)
        FlatInFeaturesOpenAccount.addPage(to, page)
        return FlatInFeaturesOpenAccount.endInFeaturesOpenAccount(to)
    }

    fun inFeaturesQuotasComputer(from: QuotasComputerOfFeatures): Int {
        val key = text(from.key.text)
        val name = all.views.computerName(from.name)
        FlatInFeaturesQuotasComputer.startInFeaturesQuotasComputer(to)
        FlatInFeaturesQuotasComputer.addKey(to, key)
        FlatInFeaturesQuotasComputer.addName(to, name)
        return FlatInFeaturesQuotasComputer.endInFeaturesQuotasComputer(to)
    }

    fun inFeaturesPanelPage(from: PanelPageOfFeatures): Int {
        val fonso = text(from.fonso.text)
        val name = from.name?.let { text(it) } ?: 0
        val face = all.views.face(from.face)
        val on = from.on?.let { all.views.computerName(it) } ?: 0
        val its = all.panel.inPanelPage(from.its)
        val trouble = from.trouble?.let { all.causes.inCausesTrouble(it) } ?: 0
        FlatInFeaturesPanelPage.startInFeaturesPanelPage(to)
        FlatInFeaturesPanelPage.addFonso(to, fonso)
        FlatInFeaturesPanelPage.addName(to, name)
        FlatInFeaturesPanelPage.addFace(to, face)
        FlatInFeaturesPanelPage.addOn(to, on)
        FlatInFeaturesPanelPage.addIts(to, its)
        FlatInFeaturesPanelPage.addTrouble(to, trouble)
        return FlatInFeaturesPanelPage.endInFeaturesPanelPage(to)
    }

    fun inFeaturesCatalogPage(from: CatalogPageOfFeatures): Int {
        val list = all.catalog.inCatalogList(from.list)
        val packageIt = from.`package`?.let { inFeaturesPackagePage(it) } ?: 0
        val sheet = from.sheet?.let { all.install.inInstallPage(it) } ?: 0
        val text = from.text?.let { all.install.inInstallText(it) } ?: 0
        val pictures = places(from.pictures) { inFeaturesPackagePicture(it) }
        val faces = places(from.faces) { pairOfFonsoIdAndFace(it) }
        val computers = places(from.computers) { pairOfComputerKeyAndComputerName(it) }
        val words = inFeaturesCatalogWords(from.words)
        FlatInFeaturesCatalogPage.startInFeaturesCatalogPage(to)
        FlatInFeaturesCatalogPage.addList(to, list)
        FlatInFeaturesCatalogPage.addPackageIt(to, packageIt)
        FlatInFeaturesCatalogPage.addSheet(to, sheet)
        FlatInFeaturesCatalogPage.addText(to, text)
        FlatInFeaturesCatalogPage.addPictures(to, pictures)
        FlatInFeaturesCatalogPage.addFaces(to, faces)
        FlatInFeaturesCatalogPage.addComputers(to, computers)
        FlatInFeaturesCatalogPage.addWords(to, words)
        return FlatInFeaturesCatalogPage.endInFeaturesCatalogPage(to)
    }

    fun inFeaturesPackagePage(from: PackagePageOfFeatures): Int {
        val id = all.catalog.inCatalogPackageId(from.id)
        val its = from.its?.let { all.catalog.inCatalogPackage(it) } ?: 0
        val review = from.review?.let { all.install.inInstallAsked(it) } ?: 0
        val approvals = places(from.approvals) { pairOfComputerKeyAndInInstallAsked(it) }
        val underWay = places(from.underWay) { all.install.inInstallUnderWay(it) }
        FlatInFeaturesPackagePage.startInFeaturesPackagePage(to)
        FlatInFeaturesPackagePage.addId(to, id)
        FlatInFeaturesPackagePage.addIts(to, its)
        FlatInFeaturesPackagePage.addReview(to, review)
        FlatInFeaturesPackagePage.addApprovals(to, approvals)
        FlatInFeaturesPackagePage.addUnderWay(to, underWay)
        return FlatInFeaturesPackagePage.endInFeaturesPackagePage(to)
    }

    fun inFeaturesPackagePicture(from: PackagePictureOfFeatures): Int {
        val digest = text(from.digest)
        val bytes = bytes(from.bytes)
        FlatInFeaturesPackagePicture.startInFeaturesPackagePicture(to)
        FlatInFeaturesPackagePicture.addDigest(to, digest)
        FlatInFeaturesPackagePicture.addBytes(to, bytes)
        return FlatInFeaturesPackagePicture.endInFeaturesPackagePicture(to)
    }

    fun inFeaturesCatalogWords(from: CatalogWordsOfFeatures): Int {
        val list = all.packagewords.inPackagewordsCatalogSays(from.list)
        val filters = places(from.filters) { all.sentences.inSentencesSentence(it) }
        val rows = places(from.rows) { inFeaturesRowWords(it) }
        val topics = places(from.topics) { inFeaturesPluginTopic(it) }
        val packageIt = from.`package`?.let { all.packagewords.inPackagewordsCatalogPackageSays(it) } ?: 0
        val missing = places(from.missing) { all.sentences.inSentencesSentence(it) }
        val underWay = places(from.underWay) { all.packagewords.inPackagewordsUnderWaySays(it) }
        val install = from.install?.let { all.packagewords.inPackagewordsInstallSays(it) } ?: 0
        val review = from.review?.let { all.packagewords.inPackagewordsReviewSays(it) } ?: 0
        val text = from.text?.let { all.packagewords.inPackagewordsTextSays(it) } ?: 0
        FlatInFeaturesCatalogWords.startInFeaturesCatalogWords(to)
        FlatInFeaturesCatalogWords.addList(to, list)
        FlatInFeaturesCatalogWords.addFilters(to, filters)
        FlatInFeaturesCatalogWords.addRows(to, rows)
        FlatInFeaturesCatalogWords.addTopics(to, topics)
        FlatInFeaturesCatalogWords.addPackageIt(to, packageIt)
        FlatInFeaturesCatalogWords.addMissing(to, missing)
        FlatInFeaturesCatalogWords.addUnderWay(to, underWay)
        FlatInFeaturesCatalogWords.addInstall(to, install)
        FlatInFeaturesCatalogWords.addReview(to, review)
        FlatInFeaturesCatalogWords.addText(to, text)
        return FlatInFeaturesCatalogWords.endInFeaturesCatalogWords(to)
    }

    fun inFeaturesRowWords(from: RowWordsOfFeatures): Int {
        val row = all.packagewords.inPackagewordsRowSays(from.row)
        val inUse = from.inUse?.let { all.packagewords.inPackagewordsRowSays(it) } ?: 0
        FlatInFeaturesRowWords.startInFeaturesRowWords(to)
        FlatInFeaturesRowWords.addRow(to, row)
        FlatInFeaturesRowWords.addInUse(to, inUse)
        from.topic?.let { present { FlatInFeaturesRowWords.addTopic(to, it.ordinal) } }
        return FlatInFeaturesRowWords.endInFeaturesRowWords(to)
    }

    fun inFeaturesPluginTopic(from: PluginTopicOfFeatures): Int {
        val code = text(from.code)
        val label = all.sentences.inSentencesSentence(from.label)
        val examples = from.examples?.let { all.packagewords.inPackagewordsLine(it) } ?: 0
        FlatInFeaturesPluginTopic.startInFeaturesPluginTopic(to)
        FlatInFeaturesPluginTopic.addCategory(to, from.category.ordinal)
        FlatInFeaturesPluginTopic.addCode(to, code)
        FlatInFeaturesPluginTopic.addLabel(to, label)
        FlatInFeaturesPluginTopic.addExamples(to, examples)
        return FlatInFeaturesPluginTopic.endInFeaturesPluginTopic(to)
    }

    fun inFeaturesConnectionsPage(from: ConnectionsPageOfFeatures): Int {
        val at = inFeaturesConnectionsAt(from.at)
        val list = all.connections.inConnectionsListPage(from.list)
        val one = from.one?.let { all.connections.inConnectionsConnectionPage(it) } ?: 0
        val problemExplanation = from.problemExplanation?.let { all.causes.inCausesTrouble(it) } ?: 0
        val changeExplanation = from.changeExplanation?.let { all.causes.inCausesTrouble(it) } ?: 0
        val draftExplanation = from.draftExplanation?.let { all.causes.inCausesTrouble(it) } ?: 0
        val tools = from.tools?.let { all.connections.inConnectionsToolsPage(it) } ?: 0
        val history = from.history?.let { all.connections.inConnectionsHistoryPage(it) } ?: 0
        val draft = from.draft?.let { all.connections.inConnectionsDraftPage(it) } ?: 0
        val onlyHere = from.onlyHere?.let { all.connections.inConnectionsOnlyHere(it) } ?: 0
        val ruleSheet = from.ruleSheet?.let { all.connections.inConnectionsRuleSheet(it) } ?: 0
        val cannotSign = from.cannotSign?.let { all.approval.inApprovalNotHere(it) } ?: 0
        val sharing = from.sharing?.let { all.connections.inConnectionsRuleSharing(it) } ?: 0
        val oneUse = from.oneUse?.let { all.connections.inConnectionsUsePage(it) } ?: 0
        val faces = places(from.faces) { inFeaturesFaceOf(it) }
        FlatInFeaturesConnectionsPage.startInFeaturesConnectionsPage(to)
        FlatInFeaturesConnectionsPage.addAt(to, at)
        FlatInFeaturesConnectionsPage.addList(to, list)
        FlatInFeaturesConnectionsPage.addOne(to, one)
        FlatInFeaturesConnectionsPage.addProblemExplanation(to, problemExplanation)
        FlatInFeaturesConnectionsPage.addChangeExplanation(to, changeExplanation)
        FlatInFeaturesConnectionsPage.addDraftExplanation(to, draftExplanation)
        FlatInFeaturesConnectionsPage.addTools(to, tools)
        FlatInFeaturesConnectionsPage.addHistory(to, history)
        FlatInFeaturesConnectionsPage.addDraft(to, draft)
        FlatInFeaturesConnectionsPage.addOnlyHere(to, onlyHere)
        FlatInFeaturesConnectionsPage.addRuleSheet(to, ruleSheet)
        FlatInFeaturesConnectionsPage.addCannotSign(to, cannotSign)
        FlatInFeaturesConnectionsPage.addSharing(to, sharing)
        FlatInFeaturesConnectionsPage.addOneUse(to, oneUse)
        FlatInFeaturesConnectionsPage.addIsChanging(to, from.isChanging)
        FlatInFeaturesConnectionsPage.addIsAdding(to, from.isAdding)
        FlatInFeaturesConnectionsPage.addFaces(to, faces)
        return FlatInFeaturesConnectionsPage.endInFeaturesConnectionsPage(to)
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

    fun inFeaturesRecoveryPage(from: RecoveryPageOfFeatures): Int = when (from) {
        is RecoveryPageOfFeatures.Card -> {
            val cardPage = inFeaturesCardPage(from.cardPage)
            FlatInFeaturesRecoveryPage.startInFeaturesRecoveryPage(to)
            FlatInFeaturesRecoveryPage.addVariant(to, FlatInFeaturesRecoveryPageVariant.Card)
            FlatInFeaturesRecoveryPage.addCardPage(to, cardPage)
            FlatInFeaturesRecoveryPage.endInFeaturesRecoveryPage(to)
        }
        is RecoveryPageOfFeatures.File -> {
            val filePage = inFeaturesFilePage(from.filePage)
            FlatInFeaturesRecoveryPage.startInFeaturesRecoveryPage(to)
            FlatInFeaturesRecoveryPage.addVariant(to, FlatInFeaturesRecoveryPageVariant.File)
            FlatInFeaturesRecoveryPage.addFilePage(to, filePage)
            FlatInFeaturesRecoveryPage.endInFeaturesRecoveryPage(to)
        }
    }

    fun inFeaturesCardPage(from: CardPageOfFeatures): Int {
        val computer = text(from.computer.text)
        val name = from.name?.let { all.views.computerName(it) } ?: 0
        val card = text(from.card)
        val now = inFeaturesCardNow(from.now)
        FlatInFeaturesCardPage.startInFeaturesCardPage(to)
        FlatInFeaturesCardPage.addComputer(to, computer)
        FlatInFeaturesCardPage.addName(to, name)
        FlatInFeaturesCardPage.addCard(to, card)
        FlatInFeaturesCardPage.addNow(to, now)
        return FlatInFeaturesCardPage.endInFeaturesCardPage(to)
    }

    fun inFeaturesCardNow(from: CardNowOfFeatures): Int = when (from) {
        CardNowOfFeatures.Reading -> {
            FlatInFeaturesCardNow.startInFeaturesCardNow(to)
            FlatInFeaturesCardNow.addVariant(to, FlatInFeaturesCardNowVariant.Reading)
            FlatInFeaturesCardNow.endInFeaturesCardNow(to)
        }
        CardNowOfFeatures.NotRead -> {
            FlatInFeaturesCardNow.startInFeaturesCardNow(to)
            FlatInFeaturesCardNow.addVariant(to, FlatInFeaturesCardNowVariant.NotRead)
            FlatInFeaturesCardNow.endInFeaturesCardNow(to)
        }
        CardNowOfFeatures.NoLongerOpen -> {
            FlatInFeaturesCardNow.startInFeaturesCardNow(to)
            FlatInFeaturesCardNow.addVariant(to, FlatInFeaturesCardNowVariant.NoLongerOpen)
            FlatInFeaturesCardNow.endInFeaturesCardNow(to)
        }
        is CardNowOfFeatures.Is -> {
            val making = inFeaturesMakingNow(from.making)
            FlatInFeaturesCardNow.startInFeaturesCardNow(to)
            FlatInFeaturesCardNow.addVariant(to, FlatInFeaturesCardNowVariant.Is)
            FlatInFeaturesCardNow.addMaking(to, making)
            FlatInFeaturesCardNow.endInFeaturesCardNow(to)
        }
    }

    fun inFeaturesMakingNow(from: MakingNowOfFeatures): Int {
        val page = all.recovery.inRecoveryPage(from.page)
        val shortKey = from.shortKey?.let { text(it) } ?: 0
        val passkey = from.passkey?.let { text(it) } ?: 0
        val remedy = from.remedy?.let { all.views.computerName(it) } ?: 0
        val explanation = from.explanation?.let { all.causes.inCausesTrouble(it) } ?: 0
        FlatInFeaturesMakingNow.startInFeaturesMakingNow(to)
        FlatInFeaturesMakingNow.addPage(to, page)
        FlatInFeaturesMakingNow.addShortKey(to, shortKey)
        FlatInFeaturesMakingNow.addPasskey(to, passkey)
        FlatInFeaturesMakingNow.addRemedy(to, remedy)
        FlatInFeaturesMakingNow.addExplanation(to, explanation)
        return FlatInFeaturesMakingNow.endInFeaturesMakingNow(to)
    }

    fun inFeaturesFilePage(from: FilePageOfFeatures): Int {
        val opening = all.recovery.inRecoveryOpeningPage(from.opening)
        val unfinished = places(from.unfinished) { inFeaturesUnfinishedFile(it) }
        FlatInFeaturesFilePage.startInFeaturesFilePage(to)
        FlatInFeaturesFilePage.addOpening(to, opening)
        FlatInFeaturesFilePage.addUnfinished(to, unfinished)
        return FlatInFeaturesFilePage.endInFeaturesFilePage(to)
    }

    fun inFeaturesUnfinishedFile(from: UnfinishedFileOfFeatures): Int {
        val computer = text(from.computer.text)
        val name = from.name?.let { all.views.computerName(it) } ?: 0
        val card = text(from.card)
        val shortKey = from.shortKey?.let { text(it) } ?: 0
        FlatInFeaturesUnfinishedFile.startInFeaturesUnfinishedFile(to)
        FlatInFeaturesUnfinishedFile.addComputer(to, computer)
        FlatInFeaturesUnfinishedFile.addName(to, name)
        FlatInFeaturesUnfinishedFile.addCard(to, card)
        FlatInFeaturesUnfinishedFile.addSince(to, from.since)
        FlatInFeaturesUnfinishedFile.addHasFile(to, from.hasFile)
        FlatInFeaturesUnfinishedFile.addShortKey(to, shortKey)
        return FlatInFeaturesUnfinishedFile.endInFeaturesUnfinishedFile(to)
    }

    fun inFeaturesThreadsPage(from: ThreadsPageOfFeatures): Int {
        val open = inFeaturesOpenThread(from.open)
        val name = from.name?.let { text(it) } ?: 0
        val otherName = from.otherName?.let { text(it) } ?: 0
        val otherFace = all.views.face(from.otherFace)
        val thread = all.threads.inThreadsThreadPage(from.thread)
        FlatInFeaturesThreadsPage.startInFeaturesThreadsPage(to)
        FlatInFeaturesThreadsPage.addOpen(to, open)
        FlatInFeaturesThreadsPage.addName(to, name)
        FlatInFeaturesThreadsPage.addOtherName(to, otherName)
        FlatInFeaturesThreadsPage.addOtherFace(to, otherFace)
        FlatInFeaturesThreadsPage.addFromAlternate(to, from.fromAlternate)
        FlatInFeaturesThreadsPage.addThread(to, thread)
        return FlatInFeaturesThreadsPage.endInFeaturesThreadsPage(to)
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

    fun inFeaturesMembersPage(from: MembersPageOfFeatures): Int {
        val its = all.members.inMembersPage(from.its)
        val computers = places(from.computers) { inFeaturesMembersComputer(it) }
        val faces = places(from.faces) { inFeaturesFaceOf(it) }
        val refused = from.refused?.let { all.causes.inCausesTrouble(it) } ?: 0
        val repairRefused = from.repairRefused?.let { all.causes.inCausesTrouble(it) } ?: 0
        FlatInFeaturesMembersPage.startInFeaturesMembersPage(to)
        FlatInFeaturesMembersPage.addIts(to, its)
        FlatInFeaturesMembersPage.addComputers(to, computers)
        FlatInFeaturesMembersPage.addFaces(to, faces)
        from.trouble?.let { present { FlatInFeaturesMembersPage.addTrouble(to, it.ordinal) } }
        FlatInFeaturesMembersPage.addRefused(to, refused)
        FlatInFeaturesMembersPage.addRepairRefused(to, repairRefused)
        return FlatInFeaturesMembersPage.endInFeaturesMembersPage(to)
    }

    fun inFeaturesMembersComputer(from: MembersComputerOfFeatures): Int {
        val key = text(from.key.text)
        val name = all.views.computerName(from.name)
        val reach = all.views.reach(from.reach)
        FlatInFeaturesMembersComputer.startInFeaturesMembersComputer(to)
        FlatInFeaturesMembersComputer.addKey(to, key)
        FlatInFeaturesMembersComputer.addName(to, name)
        FlatInFeaturesMembersComputer.addReach(to, reach)
        return FlatInFeaturesMembersComputer.endInFeaturesMembersComputer(to)
    }

    fun inFeaturesWorkerPage(from: WorkerPageOfFeatures): Int {
        val about = inFeaturesOpenWorker(from.about)
        val computer = from.computer?.let { all.views.computerName(it) } ?: 0
        val controls = all.worker.inWorkerView(from.controls)
        FlatInFeaturesWorkerPage.startInFeaturesWorkerPage(to)
        FlatInFeaturesWorkerPage.addAbout(to, about)
        FlatInFeaturesWorkerPage.addComputer(to, computer)
        FlatInFeaturesWorkerPage.addControls(to, controls)
        return FlatInFeaturesWorkerPage.endInFeaturesWorkerPage(to)
    }

    fun inFeaturesOpenWorker(from: OpenWorkerOfFeatures): Int {
        val fonso = text(from.fonso.text)
        val work = all.details.inDetailsWorkKey(from.work)
        FlatInFeaturesOpenWorker.startInFeaturesOpenWorker(to)
        FlatInFeaturesOpenWorker.addFonso(to, fonso)
        FlatInFeaturesOpenWorker.addWork(to, work)
        return FlatInFeaturesOpenWorker.endInFeaturesOpenWorker(to)
    }

    fun inFeaturesRestorePage(from: RestorePageOfFeatures): Int {
        val computer = text(from.computer.text)
        val run = from.run?.let { inFeaturesRestoreRun(it) } ?: 0
        val checklist = from.checklist?.let { inFeaturesRestoreChecklist(it) } ?: 0
        val notice = from.notice?.let { inFeaturesRestoreNotice(it) } ?: 0
        FlatInFeaturesRestorePage.startInFeaturesRestorePage(to)
        FlatInFeaturesRestorePage.addComputer(to, computer)
        FlatInFeaturesRestorePage.addRun(to, run)
        FlatInFeaturesRestorePage.addChecklist(to, checklist)
        FlatInFeaturesRestorePage.addNotice(to, notice)
        return FlatInFeaturesRestorePage.endInFeaturesRestorePage(to)
    }

    fun inFeaturesRestoreRun(from: RestoreRunOfFeatures): Int {
        val id = from.id?.let { text(it) } ?: 0
        val heading = all.sentences.inSentencesSentence(from.heading)
        val phase = from.phase?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val progress = from.progress?.let { inFeaturesRestoreProgress(it) } ?: 0
        val causes = places(from.causes) { inFeaturesRestoreCause(it) }
        val unchanged = from.unchanged?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val lostRemoved = from.lostRemoved?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val continuation = from.continuation?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val chats = from.chats?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val parts = places(from.parts) { inFeaturesRestorePart(it) }
        FlatInFeaturesRestoreRun.startInFeaturesRestoreRun(to)
        FlatInFeaturesRestoreRun.addId(to, id)
        FlatInFeaturesRestoreRun.addHeading(to, heading)
        FlatInFeaturesRestoreRun.addPhase(to, phase)
        FlatInFeaturesRestoreRun.addProgress(to, progress)
        FlatInFeaturesRestoreRun.addCauses(to, causes)
        FlatInFeaturesRestoreRun.addUnchanged(to, unchanged)
        FlatInFeaturesRestoreRun.addLostRemoved(to, lostRemoved)
        FlatInFeaturesRestoreRun.addContinuation(to, continuation)
        FlatInFeaturesRestoreRun.addIsUnfinished(to, from.isUnfinished)
        FlatInFeaturesRestoreRun.addChats(to, chats)
        FlatInFeaturesRestoreRun.addParts(to, parts)
        return FlatInFeaturesRestoreRun.endInFeaturesRestoreRun(to)
    }

    fun inFeaturesRestoreProgress(from: RestoreProgressOfFeatures): Int {
        val text = all.sentences.inSentencesSentence(from.text)
        FlatInFeaturesRestoreProgress.startInFeaturesRestoreProgress(to)
        FlatInFeaturesRestoreProgress.addText(to, text)
        FlatInFeaturesRestoreProgress.addDone(to, from.done)
        FlatInFeaturesRestoreProgress.addTotal(to, from.total)
        return FlatInFeaturesRestoreProgress.endInFeaturesRestoreProgress(to)
    }

    fun inFeaturesRestoreCause(from: RestoreCauseOfFeatures): Int {
        val text = all.sentences.inSentencesSentence(from.text)
        val advice = from.advice?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val step = from.step?.let { all.causes.inCausesLeads(it) } ?: 0
        FlatInFeaturesRestoreCause.startInFeaturesRestoreCause(to)
        FlatInFeaturesRestoreCause.addText(to, text)
        FlatInFeaturesRestoreCause.addAdvice(to, advice)
        FlatInFeaturesRestoreCause.addStep(to, step)
        return FlatInFeaturesRestoreCause.endInFeaturesRestoreCause(to)
    }

    fun inFeaturesRestorePart(from: RestorePartOfFeatures): Int {
        val name = all.sentences.inSentencesSentence(from.name)
        val state = from.state?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val progress = from.progress?.let { inFeaturesRestoreProgress(it) } ?: 0
        val causes = places(from.causes) { inFeaturesRestoreCause(it) }
        FlatInFeaturesRestorePart.startInFeaturesRestorePart(to)
        FlatInFeaturesRestorePart.addName(to, name)
        FlatInFeaturesRestorePart.addState(to, state)
        FlatInFeaturesRestorePart.addIsBack(to, from.isBack)
        FlatInFeaturesRestorePart.addProgress(to, progress)
        FlatInFeaturesRestorePart.addCauses(to, causes)
        return FlatInFeaturesRestorePart.endInFeaturesRestorePart(to)
    }

    fun inFeaturesRestoreChecklist(from: RestoreChecklistOfFeatures): Int {
        val run = from.run?.let { text(it) } ?: 0
        val heading = all.sentences.inSentencesSentence(from.heading)
        val rows = places(from.rows) { inFeaturesRestoreTask(it) }
        FlatInFeaturesRestoreChecklist.startInFeaturesRestoreChecklist(to)
        FlatInFeaturesRestoreChecklist.addRun(to, run)
        FlatInFeaturesRestoreChecklist.addHeading(to, heading)
        FlatInFeaturesRestoreChecklist.addRows(to, rows)
        return FlatInFeaturesRestoreChecklist.endInFeaturesRestoreChecklist(to)
    }

    fun inFeaturesRestoreTask(from: RestoreTaskOfFeatures): Int {
        val id = from.id?.let { text(it) } ?: 0
        val causes = places(from.causes) { inFeaturesRestoreCause(it) }
        FlatInFeaturesRestoreTask.startInFeaturesRestoreTask(to)
        FlatInFeaturesRestoreTask.addId(to, id)
        FlatInFeaturesRestoreTask.addCanTick(to, from.canTick)
        from.done?.let { present { FlatInFeaturesRestoreTask.addDone(to, it) } }
        FlatInFeaturesRestoreTask.addPending(to, from.pending)
        FlatInFeaturesRestoreTask.addCauses(to, causes)
        return FlatInFeaturesRestoreTask.endInFeaturesRestoreTask(to)
    }

    fun inFeaturesRestoreNotice(from: RestoreNoticeOfFeatures): Int {
        val text = all.sentences.inSentencesSentence(from.text)
        val causes = places(from.causes) { inFeaturesRestoreCause(it) }
        FlatInFeaturesRestoreNotice.startInFeaturesRestoreNotice(to)
        FlatInFeaturesRestoreNotice.addText(to, text)
        FlatInFeaturesRestoreNotice.addCauses(to, causes)
        return FlatInFeaturesRestoreNotice.endInFeaturesRestoreNotice(to)
    }

    fun inFeaturesComputerDevicesPage(from: ComputerDevicesPageOfFeatures): Int {
        val computer = text(from.computer.text)
        val status = inFeaturesDevicesStatus(from.status)
        val section = from.section?.let { inFeaturesDevicesSection(it) } ?: 0
        val approvalKey = from.approvalKey?.let { inFeaturesApprovalKeyCard(it) } ?: 0
        val confirmation = from.confirmation?.let { inFeaturesDevicesConfirmation(it) } ?: 0
        val outcome = from.outcome?.let { inFeaturesDevicesOutcome(it) } ?: 0
        FlatInFeaturesComputerDevicesPage.startInFeaturesComputerDevicesPage(to)
        FlatInFeaturesComputerDevicesPage.addComputer(to, computer)
        FlatInFeaturesComputerDevicesPage.addStatus(to, status)
        FlatInFeaturesComputerDevicesPage.addSection(to, section)
        FlatInFeaturesComputerDevicesPage.addApprovalKey(to, approvalKey)
        FlatInFeaturesComputerDevicesPage.addBusy(to, from.busy)
        FlatInFeaturesComputerDevicesPage.addConfirmation(to, confirmation)
        FlatInFeaturesComputerDevicesPage.addOutcome(to, outcome)
        return FlatInFeaturesComputerDevicesPage.endInFeaturesComputerDevicesPage(to)
    }

    fun inFeaturesDevicesStatus(from: DevicesStatusOfFeatures): Int = when (from) {
        is DevicesStatusOfFeatures.Waiting -> {
            val devicesBlocked = inFeaturesDevicesBlocked(from.devicesBlocked)
            FlatInFeaturesDevicesStatus.startInFeaturesDevicesStatus(to)
            FlatInFeaturesDevicesStatus.addVariant(to, FlatInFeaturesDevicesStatusVariant.Waiting)
            FlatInFeaturesDevicesStatus.addDevicesBlocked(to, devicesBlocked)
            FlatInFeaturesDevicesStatus.endInFeaturesDevicesStatus(to)
        }
        DevicesStatusOfFeatures.Unsupported -> {
            FlatInFeaturesDevicesStatus.startInFeaturesDevicesStatus(to)
            FlatInFeaturesDevicesStatus.addVariant(to, FlatInFeaturesDevicesStatusVariant.Unsupported)
            FlatInFeaturesDevicesStatus.endInFeaturesDevicesStatus(to)
        }
        DevicesStatusOfFeatures.Current -> {
            FlatInFeaturesDevicesStatus.startInFeaturesDevicesStatus(to)
            FlatInFeaturesDevicesStatus.addVariant(to, FlatInFeaturesDevicesStatusVariant.Current)
            FlatInFeaturesDevicesStatus.endInFeaturesDevicesStatus(to)
        }
    }

    fun inFeaturesDevicesBlocked(from: DevicesBlockedOfFeatures): Int = when (from) {
        DevicesBlockedOfFeatures.Offline -> {
            FlatInFeaturesDevicesBlocked.startInFeaturesDevicesBlocked(to)
            FlatInFeaturesDevicesBlocked.addVariant(to, FlatInFeaturesDevicesBlockedVariant.Offline)
            FlatInFeaturesDevicesBlocked.endInFeaturesDevicesBlocked(to)
        }
        DevicesBlockedOfFeatures.NoPhoneProof -> {
            FlatInFeaturesDevicesBlocked.startInFeaturesDevicesBlocked(to)
            FlatInFeaturesDevicesBlocked.addVariant(to, FlatInFeaturesDevicesBlockedVariant.NoPhoneProof)
            FlatInFeaturesDevicesBlocked.endInFeaturesDevicesBlocked(to)
        }
        DevicesBlockedOfFeatures.Identity -> {
            FlatInFeaturesDevicesBlocked.startInFeaturesDevicesBlocked(to)
            FlatInFeaturesDevicesBlocked.addVariant(to, FlatInFeaturesDevicesBlockedVariant.Identity)
            FlatInFeaturesDevicesBlocked.endInFeaturesDevicesBlocked(to)
        }
        DevicesBlockedOfFeatures.NoReading -> {
            FlatInFeaturesDevicesBlocked.startInFeaturesDevicesBlocked(to)
            FlatInFeaturesDevicesBlocked.addVariant(to, FlatInFeaturesDevicesBlockedVariant.NoReading)
            FlatInFeaturesDevicesBlocked.endInFeaturesDevicesBlocked(to)
        }
        DevicesBlockedOfFeatures.MissingOperation -> {
            FlatInFeaturesDevicesBlocked.startInFeaturesDevicesBlocked(to)
            FlatInFeaturesDevicesBlocked.addVariant(to, FlatInFeaturesDevicesBlockedVariant.MissingOperation)
            FlatInFeaturesDevicesBlocked.endInFeaturesDevicesBlocked(to)
        }
        is DevicesBlockedOfFeatures.Offer -> {
            FlatInFeaturesDevicesBlocked.startInFeaturesDevicesBlocked(to)
            FlatInFeaturesDevicesBlocked.addVariant(to, FlatInFeaturesDevicesBlockedVariant.Offer)
            FlatInFeaturesDevicesBlocked.addDevicesOffer(to, from.devicesOffer.ordinal)
            FlatInFeaturesDevicesBlocked.endInFeaturesDevicesBlocked(to)
        }
        DevicesBlockedOfFeatures.NoApprovalKey -> {
            FlatInFeaturesDevicesBlocked.startInFeaturesDevicesBlocked(to)
            FlatInFeaturesDevicesBlocked.addVariant(to, FlatInFeaturesDevicesBlockedVariant.NoApprovalKey)
            FlatInFeaturesDevicesBlocked.endInFeaturesDevicesBlocked(to)
        }
        DevicesBlockedOfFeatures.Busy -> {
            FlatInFeaturesDevicesBlocked.startInFeaturesDevicesBlocked(to)
            FlatInFeaturesDevicesBlocked.addVariant(to, FlatInFeaturesDevicesBlockedVariant.Busy)
            FlatInFeaturesDevicesBlocked.endInFeaturesDevicesBlocked(to)
        }
        DevicesBlockedOfFeatures.RefreshNeedsCheck -> {
            FlatInFeaturesDevicesBlocked.startInFeaturesDevicesBlocked(to)
            FlatInFeaturesDevicesBlocked.addVariant(to, FlatInFeaturesDevicesBlockedVariant.RefreshNeedsCheck)
            FlatInFeaturesDevicesBlocked.endInFeaturesDevicesBlocked(to)
        }
        DevicesBlockedOfFeatures.Unsettled -> {
            FlatInFeaturesDevicesBlocked.startInFeaturesDevicesBlocked(to)
            FlatInFeaturesDevicesBlocked.addVariant(to, FlatInFeaturesDevicesBlockedVariant.Unsettled)
            FlatInFeaturesDevicesBlocked.endInFeaturesDevicesBlocked(to)
        }
    }

    fun inFeaturesDevicesSection(from: DevicesSectionOfFeatures): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val rename = from.rename?.let { inFeaturesDevicesRename(it) } ?: 0
        val rows = places(from.rows) { inFeaturesDevicesRow(it) }
        val links = places(from.links) { inFeaturesDevicesLink(it) }
        val lines = places(from.lines) { all.sentences.inSentencesSentence(it) }
        FlatInFeaturesDevicesSection.startInFeaturesDevicesSection(to)
        FlatInFeaturesDevicesSection.addTitle(to, title)
        FlatInFeaturesDevicesSection.addRename(to, rename)
        FlatInFeaturesDevicesSection.addRows(to, rows)
        FlatInFeaturesDevicesSection.addLinks(to, links)
        FlatInFeaturesDevicesSection.addLines(to, lines)
        return FlatInFeaturesDevicesSection.endInFeaturesDevicesSection(to)
    }

    fun inFeaturesDevicesRename(from: DevicesRenameOfFeatures): Int {
        val label = all.sentences.inSentencesSentence(from.label)
        val main = from.main?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val name = from.name?.let { text(it) } ?: 0
        val noName = all.sentences.inSentencesSentence(from.noName)
        val button = from.button?.let { inFeaturesDevicesButton(it) } ?: 0
        val why = from.why?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val blocked = from.blocked?.let { inFeaturesDevicesBlocked(it) } ?: 0
        val ask = all.sentences.inSentencesSentence(from.ask)
        val text = all.sentences.inSentencesSentence(from.text)
        val save = all.sentences.inSentencesSentence(from.save)
        val cancel = all.sentences.inSentencesSentence(from.cancel)
        FlatInFeaturesDevicesRename.startInFeaturesDevicesRename(to)
        FlatInFeaturesDevicesRename.addLabel(to, label)
        FlatInFeaturesDevicesRename.addMain(to, main)
        FlatInFeaturesDevicesRename.addName(to, name)
        FlatInFeaturesDevicesRename.addNoName(to, noName)
        FlatInFeaturesDevicesRename.addButton(to, button)
        FlatInFeaturesDevicesRename.addWhy(to, why)
        FlatInFeaturesDevicesRename.addBlocked(to, blocked)
        FlatInFeaturesDevicesRename.addAsk(to, ask)
        FlatInFeaturesDevicesRename.addText(to, text)
        FlatInFeaturesDevicesRename.addSave(to, save)
        FlatInFeaturesDevicesRename.addCancel(to, cancel)
        return FlatInFeaturesDevicesRename.endInFeaturesDevicesRename(to)
    }

    fun inFeaturesDevicesButton(from: DevicesButtonOfFeatures): Int {
        val label = all.sentences.inSentencesSentence(from.label)
        FlatInFeaturesDevicesButton.startInFeaturesDevicesButton(to)
        FlatInFeaturesDevicesButton.addLabel(to, label)
        from.handle?.let { present { FlatInFeaturesDevicesButton.addHandle(to, it) } }
        return FlatInFeaturesDevicesButton.endInFeaturesDevicesButton(to)
    }

    fun inFeaturesDevicesRow(from: DevicesRowOfFeatures): Int {
        val fingerprint = text(from.fingerprint)
        val name = all.sentences.inSentencesSentence(from.name)
        val details = places(from.details) { all.sentences.inSentencesSentence(it) }
        val button = from.button?.let { inFeaturesDevicesButton(it) } ?: 0
        val why = from.why?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val blocked = from.blocked?.let { inFeaturesDevicesBlocked(it) } ?: 0
        FlatInFeaturesDevicesRow.startInFeaturesDevicesRow(to)
        FlatInFeaturesDevicesRow.addFingerprint(to, fingerprint)
        FlatInFeaturesDevicesRow.addDuplicateName(to, from.duplicateName)
        FlatInFeaturesDevicesRow.addIcon(to, from.icon.ordinal)
        FlatInFeaturesDevicesRow.addName(to, name)
        FlatInFeaturesDevicesRow.addDetails(to, details)
        FlatInFeaturesDevicesRow.addButton(to, button)
        FlatInFeaturesDevicesRow.addWhy(to, why)
        FlatInFeaturesDevicesRow.addBlocked(to, blocked)
        return FlatInFeaturesDevicesRow.endInFeaturesDevicesRow(to)
    }

    fun inFeaturesDevicesLink(from: DevicesLinkOfFeatures): Int {
        val left = text(from.left)
        val right = text(from.right)
        val text = all.sentences.inSentencesSentence(from.text)
        val button = from.button?.let { inFeaturesDevicesButton(it) } ?: 0
        val why = from.why?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val blocked = from.blocked?.let { inFeaturesDevicesBlocked(it) } ?: 0
        FlatInFeaturesDevicesLink.startInFeaturesDevicesLink(to)
        FlatInFeaturesDevicesLink.addLeft(to, left)
        FlatInFeaturesDevicesLink.addRight(to, right)
        FlatInFeaturesDevicesLink.addText(to, text)
        FlatInFeaturesDevicesLink.addButton(to, button)
        FlatInFeaturesDevicesLink.addWhy(to, why)
        FlatInFeaturesDevicesLink.addBlocked(to, blocked)
        return FlatInFeaturesDevicesLink.endInFeaturesDevicesLink(to)
    }

    fun inFeaturesApprovalKeyCard(from: ApprovalKeyCardOfFeatures): Int {
        val words = all.approvalwords.inApprovalwordsAskAgainWords(from.words)
        FlatInFeaturesApprovalKeyCard.startInFeaturesApprovalKeyCard(to)
        FlatInFeaturesApprovalKeyCard.addCanPress(to, from.canPress)
        FlatInFeaturesApprovalKeyCard.addIsUnderWay(to, from.isUnderWay)
        FlatInFeaturesApprovalKeyCard.addWords(to, words)
        return FlatInFeaturesApprovalKeyCard.endInFeaturesApprovalKeyCard(to)
    }

    fun inFeaturesDevicesConfirmation(from: DevicesConfirmationOfFeatures): Int {
        val computer = inFeaturesDevicesPeer(from.computer)
        val target = inFeaturesDevicesPeer(from.target)
        val title = all.sentences.inSentencesSentence(from.title)
        val texts = places(from.texts) { all.sentences.inSentencesSentence(it) }
        val yes = all.sentences.inSentencesSentence(from.yes)
        val no = all.sentences.inSentencesSentence(from.no)
        FlatInFeaturesDevicesConfirmation.startInFeaturesDevicesConfirmation(to)
        FlatInFeaturesDevicesConfirmation.addHandle(to, from.handle)
        FlatInFeaturesDevicesConfirmation.addComputer(to, computer)
        FlatInFeaturesDevicesConfirmation.addTarget(to, target)
        FlatInFeaturesDevicesConfirmation.addCheck(to, from.check)
        FlatInFeaturesDevicesConfirmation.addTitle(to, title)
        FlatInFeaturesDevicesConfirmation.addTexts(to, texts)
        FlatInFeaturesDevicesConfirmation.addYes(to, yes)
        FlatInFeaturesDevicesConfirmation.addNo(to, no)
        return FlatInFeaturesDevicesConfirmation.endInFeaturesDevicesConfirmation(to)
    }

    fun inFeaturesDevicesPeer(from: DevicesPeerOfFeatures): Int {
        val fingerprint = text(from.fingerprint)
        val name = from.name?.let { text(it) } ?: 0
        FlatInFeaturesDevicesPeer.startInFeaturesDevicesPeer(to)
        FlatInFeaturesDevicesPeer.addFingerprint(to, fingerprint)
        FlatInFeaturesDevicesPeer.addName(to, name)
        FlatInFeaturesDevicesPeer.addDuplicateName(to, from.duplicateName)
        return FlatInFeaturesDevicesPeer.endInFeaturesDevicesPeer(to)
    }

    fun inFeaturesDevicesOutcome(from: DevicesOutcomeOfFeatures): Int {
        val computer = inFeaturesDevicesPeer(from.computer)
        val action = inFeaturesDevicesAction(from.action)
        val name = from.name?.let { text(it) } ?: 0
        val result = inFeaturesDevicesResult(from.result)
        val text = from.text?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInFeaturesDevicesOutcome.startInFeaturesDevicesOutcome(to)
        FlatInFeaturesDevicesOutcome.addComputer(to, computer)
        FlatInFeaturesDevicesOutcome.addAction(to, action)
        FlatInFeaturesDevicesOutcome.addName(to, name)
        FlatInFeaturesDevicesOutcome.addResult(to, result)
        FlatInFeaturesDevicesOutcome.addText(to, text)
        return FlatInFeaturesDevicesOutcome.endInFeaturesDevicesOutcome(to)
    }

    fun inFeaturesDevicesAction(from: DevicesActionOfFeatures): Int = when (from) {
        DevicesActionOfFeatures.Rename -> {
            FlatInFeaturesDevicesAction.startInFeaturesDevicesAction(to)
            FlatInFeaturesDevicesAction.addVariant(to, FlatInFeaturesDevicesActionVariant.Rename)
            FlatInFeaturesDevicesAction.endInFeaturesDevicesAction(to)
        }
        is DevicesActionOfFeatures.Unpair -> {
            val target = inFeaturesDevicesPeer(from.target)
            FlatInFeaturesDevicesAction.startInFeaturesDevicesAction(to)
            FlatInFeaturesDevicesAction.addVariant(to, FlatInFeaturesDevicesActionVariant.Unpair)
            FlatInFeaturesDevicesAction.addTarget(to, target)
            FlatInFeaturesDevicesAction.addCheck(to, from.check)
            FlatInFeaturesDevicesAction.endInFeaturesDevicesAction(to)
        }
        is DevicesActionOfFeatures.Introduce -> {
            val left = inFeaturesDevicesPeer(from.left)
            val right = inFeaturesDevicesPeer(from.right)
            FlatInFeaturesDevicesAction.startInFeaturesDevicesAction(to)
            FlatInFeaturesDevicesAction.addVariant(to, FlatInFeaturesDevicesActionVariant.Introduce)
            FlatInFeaturesDevicesAction.addLeft(to, left)
            FlatInFeaturesDevicesAction.addRight(to, right)
            FlatInFeaturesDevicesAction.endInFeaturesDevicesAction(to)
        }
    }

    fun inFeaturesDevicesResult(from: DevicesResultOfFeatures): Int = when (from) {
        DevicesResultOfFeatures.Confirmed -> {
            FlatInFeaturesDevicesResult.startInFeaturesDevicesResult(to)
            FlatInFeaturesDevicesResult.addVariant(to, FlatInFeaturesDevicesResultVariant.Confirmed)
            FlatInFeaturesDevicesResult.endInFeaturesDevicesResult(to)
        }
        DevicesResultOfFeatures.Cancelled -> {
            FlatInFeaturesDevicesResult.startInFeaturesDevicesResult(to)
            FlatInFeaturesDevicesResult.addVariant(to, FlatInFeaturesDevicesResultVariant.Cancelled)
            FlatInFeaturesDevicesResult.endInFeaturesDevicesResult(to)
        }
        is DevicesResultOfFeatures.NotSent -> {
            FlatInFeaturesDevicesResult.startInFeaturesDevicesResult(to)
            FlatInFeaturesDevicesResult.addVariant(to, FlatInFeaturesDevicesResultVariant.NotSent)
            FlatInFeaturesDevicesResult.addDevicesNotSent(to, from.devicesNotSent.ordinal)
            FlatInFeaturesDevicesResult.endInFeaturesDevicesResult(to)
        }
        is DevicesResultOfFeatures.Refused -> {
            FlatInFeaturesDevicesResult.startInFeaturesDevicesResult(to)
            FlatInFeaturesDevicesResult.addVariant(to, FlatInFeaturesDevicesResultVariant.Refused)
            FlatInFeaturesDevicesResult.addDevicesRefusal(to, from.devicesRefusal.ordinal)
            FlatInFeaturesDevicesResult.endInFeaturesDevicesResult(to)
        }
        DevicesResultOfFeatures.Unknown -> {
            FlatInFeaturesDevicesResult.startInFeaturesDevicesResult(to)
            FlatInFeaturesDevicesResult.addVariant(to, FlatInFeaturesDevicesResultVariant.Unknown)
            FlatInFeaturesDevicesResult.endInFeaturesDevicesResult(to)
        }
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

    private fun pairOfComputerKeyAndComputerName(from: Pair<ComputerKey, ComputerName>): Int {
        val first = text(from.first.text)
        val second = all.views.computerName(from.second)
        FlatPairOfComputerKeyAndComputerName.startPairOfComputerKeyAndComputerName(to)
        FlatPairOfComputerKeyAndComputerName.addFirst(to, first)
        FlatPairOfComputerKeyAndComputerName.addSecond(to, second)
        return FlatPairOfComputerKeyAndComputerName.endPairOfComputerKeyAndComputerName(to)
    }

    private fun pairOfComputerKeyAndInApprovalNotHere(from: Pair<ComputerKey, NotHereOfApproval>): Int {
        val first = text(from.first.text)
        val second = all.approval.inApprovalNotHere(from.second)
        FlatPairOfComputerKeyAndInApprovalNotHere.startPairOfComputerKeyAndInApprovalNotHere(to)
        FlatPairOfComputerKeyAndInApprovalNotHere.addFirst(to, first)
        FlatPairOfComputerKeyAndInApprovalNotHere.addSecond(to, second)
        return FlatPairOfComputerKeyAndInApprovalNotHere.endPairOfComputerKeyAndInApprovalNotHere(to)
    }

    private fun pairOfComputerKeyAndInInstallAsked(from: Pair<ComputerKey, AskedOfInstall>): Int {
        val first = text(from.first.text)
        val second = all.install.inInstallAsked(from.second)
        FlatPairOfComputerKeyAndInInstallAsked.startPairOfComputerKeyAndInInstallAsked(to)
        FlatPairOfComputerKeyAndInInstallAsked.addFirst(to, first)
        FlatPairOfComputerKeyAndInInstallAsked.addSecond(to, second)
        return FlatPairOfComputerKeyAndInInstallAsked.endPairOfComputerKeyAndInInstallAsked(to)
    }

    private fun pairOfComputerKeyAndInProgramsProgram(from: Pair<ComputerKey, ProgramOfPrograms>): Int {
        val first = text(from.first.text)
        val second = all.programs.inProgramsProgram(from.second)
        FlatPairOfComputerKeyAndInProgramsProgram.startPairOfComputerKeyAndInProgramsProgram(to)
        FlatPairOfComputerKeyAndInProgramsProgram.addFirst(to, first)
        FlatPairOfComputerKeyAndInProgramsProgram.addSecond(to, second)
        return FlatPairOfComputerKeyAndInProgramsProgram.endPairOfComputerKeyAndInProgramsProgram(to)
    }

    private fun pairOfFonsoIdAndFace(from: Pair<FonsoId, Face>): Int {
        val first = text(from.first.text)
        val second = all.views.face(from.second)
        FlatPairOfFonsoIdAndFace.startPairOfFonsoIdAndFace(to)
        FlatPairOfFonsoIdAndFace.addFirst(to, first)
        FlatPairOfFonsoIdAndFace.addSecond(to, second)
        return FlatPairOfFonsoIdAndFace.endPairOfFonsoIdAndFace(to)
    }

    private fun pairOfFonsoIdAndInSentencesSentence(from: Pair<FonsoId, SentenceOfSentences>): Int {
        val first = text(from.first.text)
        val second = all.sentences.inSentencesSentence(from.second)
        FlatPairOfFonsoIdAndInSentencesSentence.startPairOfFonsoIdAndInSentencesSentence(to)
        FlatPairOfFonsoIdAndInSentencesSentence.addFirst(to, first)
        FlatPairOfFonsoIdAndInSentencesSentence.addSecond(to, second)
        return FlatPairOfFonsoIdAndInSentencesSentence.endPairOfFonsoIdAndInSentencesSentence(to)
    }

    private fun pairOfInHistoryWhoseAndInSentencesSentence(from: Pair<WhoseOfHistory, SentenceOfSentences>): Int {
        val second = all.sentences.inSentencesSentence(from.second)
        FlatPairOfInHistoryWhoseAndInSentencesSentence.startPairOfInHistoryWhoseAndInSentencesSentence(to)
        FlatPairOfInHistoryWhoseAndInSentencesSentence.addFirst(to, from.first.ordinal)
        FlatPairOfInHistoryWhoseAndInSentencesSentence.addSecond(to, second)
        return FlatPairOfInHistoryWhoseAndInSentencesSentence.endPairOfInHistoryWhoseAndInSentencesSentence(to)
    }
}
