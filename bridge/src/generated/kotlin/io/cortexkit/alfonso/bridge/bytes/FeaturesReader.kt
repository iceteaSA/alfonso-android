// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.SavedForm
import io.cortexkit.alfonso.bridge.connections.Seen as SeenOfConnections
import io.cortexkit.alfonso.bridge.features.AutomationsPage as AutomationsPageOfFeatures
import io.cortexkit.alfonso.bridge.features.BudgetsPage as BudgetsPageOfFeatures
import io.cortexkit.alfonso.bridge.features.CardNow as CardNowOfFeatures
import io.cortexkit.alfonso.bridge.features.CardOfMessage as CardOfMessageOfFeatures
import io.cortexkit.alfonso.bridge.features.CardPage as CardPageOfFeatures
import io.cortexkit.alfonso.bridge.features.CatalogPage as CatalogPageOfFeatures
import io.cortexkit.alfonso.bridge.features.ComputerOfPlaces as ComputerOfPlacesOfFeatures
import io.cortexkit.alfonso.bridge.features.ConnectionsAt as ConnectionsAtOfFeatures
import io.cortexkit.alfonso.bridge.features.ConnectionsPage as ConnectionsPageOfFeatures
import io.cortexkit.alfonso.bridge.features.ContextOf as ContextOfOfFeatures
import io.cortexkit.alfonso.bridge.features.ContextOn as ContextOnOfFeatures
import io.cortexkit.alfonso.bridge.features.ContextPage as ContextPageOfFeatures
import io.cortexkit.alfonso.bridge.features.ContextShown as ContextShownOfFeatures
import io.cortexkit.alfonso.bridge.features.ContextTab as ContextTabOfFeatures
import io.cortexkit.alfonso.bridge.features.ContextView as ContextViewOfFeatures
import io.cortexkit.alfonso.bridge.features.FaceOf as FaceOfOfFeatures
import io.cortexkit.alfonso.bridge.features.FilePage as FilePageOfFeatures
import io.cortexkit.alfonso.bridge.features.FoldersPage as FoldersPageOfFeatures
import io.cortexkit.alfonso.bridge.features.HireOf as HireOfOfFeatures
import io.cortexkit.alfonso.bridge.features.HiringAt as HiringAtOfFeatures
import io.cortexkit.alfonso.bridge.features.HiringPage as HiringPageOfFeatures
import io.cortexkit.alfonso.bridge.features.HistoryPage as HistoryPageOfFeatures
import io.cortexkit.alfonso.bridge.features.JourneyPage as JourneyPageOfFeatures
import io.cortexkit.alfonso.bridge.features.LastWord as LastWordOfFeatures
import io.cortexkit.alfonso.bridge.features.Lines as LinesOfFeatures
import io.cortexkit.alfonso.bridge.features.LinkedServices as LinkedServicesOfFeatures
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
import io.cortexkit.alfonso.bridge.features.OpenConnection as OpenConnectionOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenContext as OpenContextOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenHiring as OpenHiringOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenHistory as OpenHistoryOfFeatures
import io.cortexkit.alfonso.bridge.features.OpenJourney as OpenJourneyOfFeatures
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
import io.cortexkit.alfonso.bridge.features.PlacesPage as PlacesPageOfFeatures
import io.cortexkit.alfonso.bridge.features.PreviewState as PreviewStateOfFeatures
import io.cortexkit.alfonso.bridge.features.ProfilePage as ProfilePageOfFeatures
import io.cortexkit.alfonso.bridge.features.ProgramsPage as ProgramsPageOfFeatures
import io.cortexkit.alfonso.bridge.features.ProjectPage as ProjectPageOfFeatures
import io.cortexkit.alfonso.bridge.features.ProposalNow as ProposalNowOfFeatures
import io.cortexkit.alfonso.bridge.features.QuotasComputer as QuotasComputerOfFeatures
import io.cortexkit.alfonso.bridge.features.QuotasPage as QuotasPageOfFeatures
import io.cortexkit.alfonso.bridge.features.ReachAt as ReachAtOfFeatures
import io.cortexkit.alfonso.bridge.features.ReachPage as ReachPageOfFeatures
import io.cortexkit.alfonso.bridge.features.ReadNow as ReadNowOfFeatures
import io.cortexkit.alfonso.bridge.features.RecoveryPage as RecoveryPageOfFeatures
import io.cortexkit.alfonso.bridge.features.RefusedMessage as RefusedMessageOfFeatures
import io.cortexkit.alfonso.bridge.features.RestorePage as RestorePageOfFeatures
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
import io.cortexkit.alfonso.bridge.features.VerifyPage as VerifyPageOfFeatures
import io.cortexkit.alfonso.bridge.features.Whole as WholeOfFeatures
import io.cortexkit.alfonso.bridge.features.Whom as WhomOfFeatures
import io.cortexkit.alfonso.bridge.features.WorkerPage as WorkerPageOfFeatures
import io.cortexkit.alfonso.bridge.flat.CauseOn as FlatCauseOn
import io.cortexkit.alfonso.bridge.flat.ComputerName as FlatComputerName
import io.cortexkit.alfonso.bridge.flat.Face as FlatFace
import io.cortexkit.alfonso.bridge.flat.Fonso as FlatFonso
import io.cortexkit.alfonso.bridge.flat.InApprovalNotHere as FlatInApprovalNotHere
import io.cortexkit.alfonso.bridge.flat.InArtifactsPage as FlatInArtifactsPage
import io.cortexkit.alfonso.bridge.flat.InAutomationsCard as FlatInAutomationsCard
import io.cortexkit.alfonso.bridge.flat.InAutomationsFacts as FlatInAutomationsFacts
import io.cortexkit.alfonso.bridge.flat.InAutomationsLine as FlatInAutomationsLine
import io.cortexkit.alfonso.bridge.flat.InAutomationsSheet as FlatInAutomationsSheet
import io.cortexkit.alfonso.bridge.flat.InAutomationsView as FlatInAutomationsView
import io.cortexkit.alfonso.bridge.flat.InBudgetsCheckPage as FlatInBudgetsCheckPage
import io.cortexkit.alfonso.bridge.flat.InBudgetsPage as FlatInBudgetsPage
import io.cortexkit.alfonso.bridge.flat.InCatalogList as FlatInCatalogList
import io.cortexkit.alfonso.bridge.flat.InCatalogPackage as FlatInCatalogPackage
import io.cortexkit.alfonso.bridge.flat.InCatalogPackageId as FlatInCatalogPackageId
import io.cortexkit.alfonso.bridge.flat.InCatalogView as FlatInCatalogView
import io.cortexkit.alfonso.bridge.flat.InCausesTrouble as FlatInCausesTrouble
import io.cortexkit.alfonso.bridge.flat.InConnectionsConnectionKey as FlatInConnectionsConnectionKey
import io.cortexkit.alfonso.bridge.flat.InConnectionsConnectionPage as FlatInConnectionsConnectionPage
import io.cortexkit.alfonso.bridge.flat.InConnectionsDraftPage as FlatInConnectionsDraftPage
import io.cortexkit.alfonso.bridge.flat.InConnectionsHistoryPage as FlatInConnectionsHistoryPage
import io.cortexkit.alfonso.bridge.flat.InConnectionsLinkedService as FlatInConnectionsLinkedService
import io.cortexkit.alfonso.bridge.flat.InConnectionsListPage as FlatInConnectionsListPage
import io.cortexkit.alfonso.bridge.flat.InConnectionsToolsPage as FlatInConnectionsToolsPage
import io.cortexkit.alfonso.bridge.flat.InConnectionsUsePage as FlatInConnectionsUsePage
import io.cortexkit.alfonso.bridge.flat.InContextFacts as FlatInContextFacts
import io.cortexkit.alfonso.bridge.flat.InContextPanelFills as FlatInContextPanelFills
import io.cortexkit.alfonso.bridge.flat.InContextStepRow as FlatInContextStepRow
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKey as FlatInDetailsWorkKey
import io.cortexkit.alfonso.bridge.flat.InFeaturesAutomationsPage as FlatInFeaturesAutomationsPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesBudgetsPage as FlatInFeaturesBudgetsPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesCardNow as FlatInFeaturesCardNow
import io.cortexkit.alfonso.bridge.flat.InFeaturesCardNowVariant as FlatInFeaturesCardNowVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesCardOfMessage as FlatInFeaturesCardOfMessage
import io.cortexkit.alfonso.bridge.flat.InFeaturesCardPage as FlatInFeaturesCardPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesCatalogPage as FlatInFeaturesCatalogPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesComputerOfPlaces as FlatInFeaturesComputerOfPlaces
import io.cortexkit.alfonso.bridge.flat.InFeaturesConnectionsAt as FlatInFeaturesConnectionsAt
import io.cortexkit.alfonso.bridge.flat.InFeaturesConnectionsAtVariant as FlatInFeaturesConnectionsAtVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesConnectionsPage as FlatInFeaturesConnectionsPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesContextOf as FlatInFeaturesContextOf
import io.cortexkit.alfonso.bridge.flat.InFeaturesContextOn as FlatInFeaturesContextOn
import io.cortexkit.alfonso.bridge.flat.InFeaturesContextPage as FlatInFeaturesContextPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesContextShown as FlatInFeaturesContextShown
import io.cortexkit.alfonso.bridge.flat.InFeaturesContextShownVariant as FlatInFeaturesContextShownVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesContextTab as FlatInFeaturesContextTab
import io.cortexkit.alfonso.bridge.flat.InFeaturesFaceOf as FlatInFeaturesFaceOf
import io.cortexkit.alfonso.bridge.flat.InFeaturesFilePage as FlatInFeaturesFilePage
import io.cortexkit.alfonso.bridge.flat.InFeaturesFoldersPage as FlatInFeaturesFoldersPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesHireOf as FlatInFeaturesHireOf
import io.cortexkit.alfonso.bridge.flat.InFeaturesHiringAt as FlatInFeaturesHiringAt
import io.cortexkit.alfonso.bridge.flat.InFeaturesHiringAtVariant as FlatInFeaturesHiringAtVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesHiringPage as FlatInFeaturesHiringPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesHistoryPage as FlatInFeaturesHistoryPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesJourneyPage as FlatInFeaturesJourneyPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesLastWord as FlatInFeaturesLastWord
import io.cortexkit.alfonso.bridge.flat.InFeaturesLines as FlatInFeaturesLines
import io.cortexkit.alfonso.bridge.flat.InFeaturesLinkedServices as FlatInFeaturesLinkedServices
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
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenConnection as FlatInFeaturesOpenConnection
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenContext as FlatInFeaturesOpenContext
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenHiring as FlatInFeaturesOpenHiring
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenHiringVariant as FlatInFeaturesOpenHiringVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenHistory as FlatInFeaturesOpenHistory
import io.cortexkit.alfonso.bridge.flat.InFeaturesOpenJourney as FlatInFeaturesOpenJourney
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
import io.cortexkit.alfonso.bridge.flat.InFeaturesPlacesPage as FlatInFeaturesPlacesPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesProfilePage as FlatInFeaturesProfilePage
import io.cortexkit.alfonso.bridge.flat.InFeaturesProgramsPage as FlatInFeaturesProgramsPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesProjectPage as FlatInFeaturesProjectPage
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
import io.cortexkit.alfonso.bridge.flat.InFeaturesRestorePage as FlatInFeaturesRestorePage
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
import io.cortexkit.alfonso.bridge.flat.InFeaturesVerifyPage as FlatInFeaturesVerifyPage
import io.cortexkit.alfonso.bridge.flat.InFeaturesWhole as FlatInFeaturesWhole
import io.cortexkit.alfonso.bridge.flat.InFeaturesWholeVariant as FlatInFeaturesWholeVariant
import io.cortexkit.alfonso.bridge.flat.InFeaturesWhom as FlatInFeaturesWhom
import io.cortexkit.alfonso.bridge.flat.InFeaturesWorkerPage as FlatInFeaturesWorkerPage
import io.cortexkit.alfonso.bridge.flat.InFoldersPage as FlatInFoldersPage
import io.cortexkit.alfonso.bridge.flat.InHiringEnded as FlatInHiringEnded
import io.cortexkit.alfonso.bridge.flat.InHiringFormPage as FlatInHiringFormPage
import io.cortexkit.alfonso.bridge.flat.InHiringHirePage as FlatInHiringHirePage
import io.cortexkit.alfonso.bridge.flat.InHiringPersonaPreview as FlatInHiringPersonaPreview
import io.cortexkit.alfonso.bridge.flat.InHiringPlaceRow as FlatInHiringPlaceRow
import io.cortexkit.alfonso.bridge.flat.InHistoryAnswer as FlatInHistoryAnswer
import io.cortexkit.alfonso.bridge.flat.InHistoryPage as FlatInHistoryPage
import io.cortexkit.alfonso.bridge.flat.InHistoryQuestion as FlatInHistoryQuestion
import io.cortexkit.alfonso.bridge.flat.InInstallAsked as FlatInInstallAsked
import io.cortexkit.alfonso.bridge.flat.InInstallPage as FlatInInstallPage
import io.cortexkit.alfonso.bridge.flat.InInstallText as FlatInInstallText
import io.cortexkit.alfonso.bridge.flat.InInstallUnderWay as FlatInInstallUnderWay
import io.cortexkit.alfonso.bridge.flat.InJourneyPage as FlatInJourneyPage
import io.cortexkit.alfonso.bridge.flat.InMakeupBar as FlatInMakeupBar
import io.cortexkit.alfonso.bridge.flat.InMakeupFrame as FlatInMakeupFrame
import io.cortexkit.alfonso.bridge.flat.InMakeupPage as FlatInMakeupPage
import io.cortexkit.alfonso.bridge.flat.InMakeupPersonaChange as FlatInMakeupPersonaChange
import io.cortexkit.alfonso.bridge.flat.InMakeupRefusedAt as FlatInMakeupRefusedAt
import io.cortexkit.alfonso.bridge.flat.InMakeupSignSheet as FlatInMakeupSignSheet
import io.cortexkit.alfonso.bridge.flat.InMakeupSummary as FlatInMakeupSummary
import io.cortexkit.alfonso.bridge.flat.InMakeupToolPage as FlatInMakeupToolPage
import io.cortexkit.alfonso.bridge.flat.InMembersOpen as FlatInMembersOpen
import io.cortexkit.alfonso.bridge.flat.InMembersPage as FlatInMembersPage
import io.cortexkit.alfonso.bridge.flat.InNoticesNoticeKey as FlatInNoticesNoticeKey
import io.cortexkit.alfonso.bridge.flat.InNoticesPage as FlatInNoticesPage
import io.cortexkit.alfonso.bridge.flat.InPanelPage as FlatInPanelPage
import io.cortexkit.alfonso.bridge.flat.InProfileKnown as FlatInProfileKnown
import io.cortexkit.alfonso.bridge.flat.InProfilePage as FlatInProfilePage
import io.cortexkit.alfonso.bridge.flat.InProgramsCard as FlatInProgramsCard
import io.cortexkit.alfonso.bridge.flat.InProgramsLine as FlatInProgramsLine
import io.cortexkit.alfonso.bridge.flat.InProgramsNeeds as FlatInProgramsNeeds
import io.cortexkit.alfonso.bridge.flat.InProgramsProgram as FlatInProgramsProgram
import io.cortexkit.alfonso.bridge.flat.InProgramsSheet as FlatInProgramsSheet
import io.cortexkit.alfonso.bridge.flat.InProgramsShown as FlatInProgramsShown
import io.cortexkit.alfonso.bridge.flat.InProjectPage as FlatInProjectPage
import io.cortexkit.alfonso.bridge.flat.InQuotasAccountKey as FlatInQuotasAccountKey
import io.cortexkit.alfonso.bridge.flat.InQuotasAccountPage as FlatInQuotasAccountPage
import io.cortexkit.alfonso.bridge.flat.InQuotasPage as FlatInQuotasPage
import io.cortexkit.alfonso.bridge.flat.InReachGroupPage as FlatInReachGroupPage
import io.cortexkit.alfonso.bridge.flat.InReachPage as FlatInReachPage
import io.cortexkit.alfonso.bridge.flat.InReachServicePage as FlatInReachServicePage
import io.cortexkit.alfonso.bridge.flat.InRecoveryOpeningPage as FlatInRecoveryOpeningPage
import io.cortexkit.alfonso.bridge.flat.InRecoveryPage as FlatInRecoveryPage
import io.cortexkit.alfonso.bridge.flat.InRestoreCard as FlatInRestoreCard
import io.cortexkit.alfonso.bridge.flat.InRunShown as FlatInRunShown
import io.cortexkit.alfonso.bridge.flat.InRunStands as FlatInRunStands
import io.cortexkit.alfonso.bridge.flat.InSecretsPage as FlatInSecretsPage
import io.cortexkit.alfonso.bridge.flat.InSecretsSheet as FlatInSecretsSheet
import io.cortexkit.alfonso.bridge.flat.InSetupPage as FlatInSetupPage
import io.cortexkit.alfonso.bridge.flat.InSetupZone as FlatInSetupZone
import io.cortexkit.alfonso.bridge.flat.InShellsCommands as FlatInShellsCommands
import io.cortexkit.alfonso.bridge.flat.InShellsCopied as FlatInShellsCopied
import io.cortexkit.alfonso.bridge.flat.InShellsShellPage as FlatInShellsShellPage
import io.cortexkit.alfonso.bridge.flat.InShellsStepLines as FlatInShellsStepLines
import io.cortexkit.alfonso.bridge.flat.InSigninsAccessPage as FlatInSigninsAccessPage
import io.cortexkit.alfonso.bridge.flat.InSigninsPage as FlatInSigninsPage
import io.cortexkit.alfonso.bridge.flat.InSigninsPlace as FlatInSigninsPlace
import io.cortexkit.alfonso.bridge.flat.InSigninsRow as FlatInSigninsRow
import io.cortexkit.alfonso.bridge.flat.InSigninsSheet as FlatInSigninsSheet
import io.cortexkit.alfonso.bridge.flat.InSigninsSignInPage as FlatInSigninsSignInPage
import io.cortexkit.alfonso.bridge.flat.InThreadsThreadPage as FlatInThreadsThreadPage
import io.cortexkit.alfonso.bridge.flat.InVerifySheet as FlatInVerifySheet
import io.cortexkit.alfonso.bridge.flat.InWorkerView as FlatInWorkerView
import io.cortexkit.alfonso.bridge.flat.PairOfComputerKeyAndComputerName as FlatPairOfComputerKeyAndComputerName
import io.cortexkit.alfonso.bridge.flat.PairOfComputerKeyAndInApprovalNotHere as FlatPairOfComputerKeyAndInApprovalNotHere
import io.cortexkit.alfonso.bridge.flat.PairOfComputerKeyAndInInstallAsked as FlatPairOfComputerKeyAndInInstallAsked
import io.cortexkit.alfonso.bridge.flat.PairOfComputerKeyAndInProgramsProgram as FlatPairOfComputerKeyAndInProgramsProgram
import io.cortexkit.alfonso.bridge.flat.PairOfFonsoIdAndFace as FlatPairOfFonsoIdAndFace
import io.cortexkit.alfonso.bridge.flat.PersonaInfo as FlatPersonaInfo
import io.cortexkit.alfonso.bridge.flat.Reach as FlatReach
import io.cortexkit.alfonso.bridge.programs.CardId as CardIdOfPrograms

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class FeaturesReader(private val all: DownReader) {
    private val inFeaturesAutomationsPageFacts = FlatInAutomationsFacts()
    private val inFeaturesAutomationsPageFonsos = FlatFonso()
    private val inFeaturesAutomationsPageLines = FlatInAutomationsLine()
    private val inFeaturesAutomationsPageSheet = FlatInAutomationsSheet()
    private val inFeaturesAutomationsPageView = FlatInAutomationsView()
    private val inFeaturesBudgetsPageCheck = FlatInBudgetsCheckPage()
    private val inFeaturesBudgetsPageComputers = FlatPairOfComputerKeyAndComputerName()
    private val inFeaturesBudgetsPageFaces = FlatPairOfFonsoIdAndFace()
    private val inFeaturesBudgetsPagePage = FlatInBudgetsPage()
    private val inFeaturesCardNowIsMaking = FlatInFeaturesMakingNow()
    private val inFeaturesCardOfMessageCard = FlatInProgramsCard()
    private val inFeaturesCardPageName = FlatComputerName()
    private val inFeaturesCardPageNow = FlatInFeaturesCardNow()
    private val inFeaturesCatalogPageComputers = FlatPairOfComputerKeyAndComputerName()
    private val inFeaturesCatalogPageFaces = FlatPairOfFonsoIdAndFace()
    private val inFeaturesCatalogPageList = FlatInCatalogList()
    private val inFeaturesCatalogPagePackageIt = FlatInFeaturesPackagePage()
    private val inFeaturesCatalogPagePictures = FlatInFeaturesPackagePicture()
    private val inFeaturesCatalogPageSheet = FlatInInstallPage()
    private val inFeaturesCatalogPageText = FlatInInstallText()
    private val inFeaturesComputerOfPlacesName = FlatComputerName()
    private val inFeaturesConnectionsAtHistoryOpenConnection = FlatInFeaturesOpenConnection()
    private val inFeaturesConnectionsAtOneOpenConnection = FlatInFeaturesOpenConnection()
    private val inFeaturesConnectionsAtToolsOpenConnection = FlatInFeaturesOpenConnection()
    private val inFeaturesConnectionsPageAt = FlatInFeaturesConnectionsAt()
    private val inFeaturesConnectionsPageDraft = FlatInConnectionsDraftPage()
    private val inFeaturesConnectionsPageFaces = FlatInFeaturesFaceOf()
    private val inFeaturesConnectionsPageHistory = FlatInConnectionsHistoryPage()
    private val inFeaturesConnectionsPageList = FlatInConnectionsListPage()
    private val inFeaturesConnectionsPageOne = FlatInConnectionsConnectionPage()
    private val inFeaturesConnectionsPageOneUse = FlatInConnectionsUsePage()
    private val inFeaturesConnectionsPageTools = FlatInConnectionsToolsPage()
    private val inFeaturesContextOfFace = FlatFace()
    private val inFeaturesContextOnName = FlatComputerName()
    private val inFeaturesContextOnReach = FlatReach()
    private val inFeaturesContextPageFonso = FlatInFeaturesContextOf()
    private val inFeaturesContextPageOn = FlatInFeaturesContextOn()
    private val inFeaturesContextPageShown = FlatInFeaturesContextShown()
    private val inFeaturesContextShownPanelPanelFills = FlatInContextPanelFills()
    private val inFeaturesContextShownTabContextTab = FlatInFeaturesContextTab()
    private val inFeaturesContextTabFacts = FlatInContextFacts()
    private val inFeaturesContextTabSteps = FlatInFeaturesStepsPiece()
    private val inFeaturesFaceOfFace = FlatFace()
    private val inFeaturesFilePageOpening = FlatInRecoveryOpeningPage()
    private val inFeaturesFilePageUnfinished = FlatInFeaturesUnfinishedFile()
    private val inFeaturesFoldersPageIts = FlatInFoldersPage()
    private val inFeaturesFoldersPageOn = FlatComputerName()
    private val inFeaturesHireOfOn = FlatComputerName()
    private val inFeaturesHireOfPage = FlatInHiringHirePage()
    private val inFeaturesHiringAtFormCreature = FlatFace()
    private val inFeaturesHiringAtFormForm = FlatInHiringFormPage()
    private val inFeaturesHiringAtFormModelsTrouble = FlatInCausesTrouble()
    private val inFeaturesHiringAtHireHire = FlatInFeaturesHireOf()
    private val inFeaturesHiringAtPlacesPlacesPage = FlatInFeaturesPlacesPage()
    private val inFeaturesHiringAtProposalProposal = FlatInFeaturesProposalNow()
    private val inFeaturesHiringPageAt = FlatInFeaturesHiringAt()
    private val inFeaturesHiringPageFaces = FlatInFeaturesFaceOf()
    private val inFeaturesHiringPageHires = FlatInFeaturesHireOf()
    private val inFeaturesHiringPageRefused = FlatInCausesTrouble()
    private val inFeaturesHistoryPageAnswer = FlatInFeaturesOpenAnswer()
    private val inFeaturesHistoryPageFaces = FlatInFeaturesFaceOf()
    private val inFeaturesHistoryPageIts = FlatInHistoryPage()
    private val inFeaturesHistoryPageQuestion = FlatInHistoryQuestion()
    private val inFeaturesHistoryPageTroubles = FlatCauseOn()
    private val inFeaturesJourneyPageIts = FlatInJourneyPage()
    private val inFeaturesLastWordComputer = FlatComputerName()
    private val inFeaturesLinesLines = FlatInShellsStepLines()
    private val inFeaturesLinesPart = FlatInFeaturesPart()
    private val inFeaturesLinkedServicesRows = FlatInConnectionsLinkedService()
    private val inFeaturesMadeOnName = FlatComputerName()
    private val inFeaturesMadeOnReach = FlatReach()
    private val inFeaturesMakeupPageBar = FlatInMakeupBar()
    private val inFeaturesMakeupPageCannotSign = FlatInApprovalNotHere()
    private val inFeaturesMakeupPageComputer = FlatInFeaturesMadeOn()
    private val inFeaturesMakeupPageFonso = FlatInFeaturesWhom()
    private val inFeaturesMakeupPageFrame = FlatInMakeupFrame()
    private val inFeaturesMakeupPageOwners = FlatInFeaturesWhom()
    private val inFeaturesMakeupPagePersona = FlatPersonaInfo()
    private val inFeaturesMakeupPagePersonaChange = FlatInMakeupPersonaChange()
    private val inFeaturesMakeupPageRefused = FlatInFeaturesMakeupRefused()
    private val inFeaturesMakeupPageRows = FlatInMakeupPage()
    private val inFeaturesMakeupPageRunning = FlatInAutomationsCard()
    private val inFeaturesMakeupPageSheet = FlatInMakeupSignSheet()
    private val inFeaturesMakeupPageSummary = FlatInMakeupSummary()
    private val inFeaturesMakeupPageTool = FlatInFeaturesOpenTool()
    private val inFeaturesMakeupPreviewPageComputer = FlatComputerName()
    private val inFeaturesMakeupPreviewPagePersona = FlatPersonaInfo()
    private val inFeaturesMakeupPreviewPageRows = FlatInMakeupPage()
    private val inFeaturesMakeupRefusedAt = FlatInMakeupRefusedAt()
    private val inFeaturesMakeupRefusedTrouble = FlatInCausesTrouble()
    private val inFeaturesMakingNowPage = FlatInRecoveryPage()
    private val inFeaturesMakingNowRemedy = FlatComputerName()
    private val inFeaturesMembersComputerName = FlatComputerName()
    private val inFeaturesMembersComputerReach = FlatReach()
    private val inFeaturesMembersPageComputers = FlatInFeaturesMembersComputer()
    private val inFeaturesMembersPageFaces = FlatInFeaturesFaceOf()
    private val inFeaturesMembersPageIts = FlatInMembersPage()
    private val inFeaturesMembersPageRefused = FlatInCausesTrouble()
    private val inFeaturesMembersPageRepairRefused = FlatInCausesTrouble()
    private val inFeaturesNeedsOfSignInNeeds = FlatInProgramsNeeds()
    private val inFeaturesNoticesPageFaces = FlatInFeaturesFaceOf()
    private val inFeaturesNoticesPageIts = FlatInNoticesPage()
    private val inFeaturesOpenAccountKey = FlatInQuotasAccountKey()
    private val inFeaturesOpenAccountPage = FlatInQuotasAccountPage()
    private val inFeaturesOpenAnswerFace = FlatFace()
    private val inFeaturesOpenAnswerIts = FlatInHistoryAnswer()
    private val inFeaturesOpenArtifactsOpenArtifacts = FlatInFeaturesOpenArtifacts()
    private val inFeaturesOpenAutomationsView = FlatInAutomationsView()
    private val inFeaturesOpenCatalogOpenCatalog = FlatInFeaturesOpenCatalog()
    private val inFeaturesOpenCatalogPackageIt = FlatInCatalogPackageId()
    private val inFeaturesOpenCatalogSheet = FlatInInstallAsked()
    private val inFeaturesOpenCatalogView = FlatInCatalogView()
    private val inFeaturesOpenConnectionKey = FlatInConnectionsConnectionKey()
    private val inFeaturesOpenConnectionsConnectionsAt = FlatInFeaturesConnectionsAt()
    private val inFeaturesOpenContextOpenContext = FlatInFeaturesOpenContext()
    private val inFeaturesOpenHiringOpenHiring = FlatInFeaturesOpenHiring()
    private val inFeaturesOpenHistoryOpenHistory = FlatInFeaturesOpenHistory()
    private val inFeaturesOpenJourneyOpenJourney = FlatInFeaturesOpenJourney()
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
    private val inFeaturesOpenToolPage = FlatInMakeupToolPage()
    private val inFeaturesOpenVerifyOpenVerify = FlatInFeaturesOpenVerify()
    private val inFeaturesOpenWorkerOpenWorker = FlatInFeaturesOpenWorker()
    private val inFeaturesOpenWorkerWork = FlatInDetailsWorkKey()
    private val inFeaturesPackagePageApprovals = FlatPairOfComputerKeyAndInInstallAsked()
    private val inFeaturesPackagePageId = FlatInCatalogPackageId()
    private val inFeaturesPackagePageIts = FlatInCatalogPackage()
    private val inFeaturesPackagePageReview = FlatInInstallAsked()
    private val inFeaturesPackagePageUnderWay = FlatInInstallUnderWay()
    private val inFeaturesPageArtifactsPage = FlatInArtifactsPage()
    private val inFeaturesPageAutomationsAutomationsPage = FlatInFeaturesAutomationsPage()
    private val inFeaturesPageBudgetsBudgetsPage = FlatInFeaturesBudgetsPage()
    private val inFeaturesPageCatalogCatalogPage = FlatInFeaturesCatalogPage()
    private val inFeaturesPageConnectionsConnectionsPage = FlatInFeaturesConnectionsPage()
    private val inFeaturesPageContextContextPage = FlatInFeaturesContextPage()
    private val inFeaturesPageFoldersFoldersPage = FlatInFeaturesFoldersPage()
    private val inFeaturesPageHiringHiringPage = FlatInFeaturesHiringPage()
    private val inFeaturesPageHistoryHistoryPage = FlatInFeaturesHistoryPage()
    private val inFeaturesPageJourneyJourneyPage = FlatInFeaturesJourneyPage()
    private val inFeaturesPageMakeupMakeupPage = FlatInFeaturesMakeupPage()
    private val inFeaturesPageMakeupPreviewMakeupPreviewPage = FlatInFeaturesMakeupPreviewPage()
    private val inFeaturesPageMembersMembersPage = FlatInFeaturesMembersPage()
    private val inFeaturesPageNoticesNoticesPage = FlatInFeaturesNoticesPage()
    private val inFeaturesPagePanelPanelPage = FlatInFeaturesPanelPage()
    private val inFeaturesPageProfileProfilePage = FlatInFeaturesProfilePage()
    private val inFeaturesPageProgramsProgramsPage = FlatInFeaturesProgramsPage()
    private val inFeaturesPageProjectProjectPage = FlatInFeaturesProjectPage()
    private val inFeaturesPageQuotasQuotasPage = FlatInFeaturesQuotasPage()
    private val inFeaturesPageReachReachPage = FlatInFeaturesReachPage()
    private val inFeaturesPageRecoveryRecoveryPage = FlatInFeaturesRecoveryPage()
    private val inFeaturesPageRestoreRestorePage = FlatInFeaturesRestorePage()
    private val inFeaturesPageRunRunPage = FlatInFeaturesRunPage()
    private val inFeaturesPageSecretsSecretsPage = FlatInFeaturesSecretsPage()
    private val inFeaturesPageSetupSetupPage = FlatInFeaturesSetupPage()
    private val inFeaturesPageShellsShellsPage = FlatInFeaturesShellsPage()
    private val inFeaturesPageSignInsSignInsPage = FlatInFeaturesSignInsPage()
    private val inFeaturesPageThreadsThreadsPage = FlatInFeaturesThreadsPage()
    private val inFeaturesPageVerifyVerifyPage = FlatInFeaturesVerifyPage()
    private val inFeaturesPageWorkerWorkerPage = FlatInFeaturesWorkerPage()
    private val inFeaturesPanelPageFace = FlatFace()
    private val inFeaturesPanelPageIts = FlatInPanelPage()
    private val inFeaturesPanelPageOn = FlatComputerName()
    private val inFeaturesPanelPageTrouble = FlatInCausesTrouble()
    private val inFeaturesPlacesPageComputers = FlatInFeaturesComputerOfPlaces()
    private val inFeaturesPlacesPageRows = FlatInHiringPlaceRow()
    private val inFeaturesProfilePageIts = FlatInProfilePage()
    private val inFeaturesProfilePageKnown = FlatInProfileKnown()
    private val inFeaturesProgramsPageCards = FlatInFeaturesCardOfMessage()
    private val inFeaturesProgramsPageComputers = FlatPairOfComputerKeyAndComputerName()
    private val inFeaturesProgramsPageSheet = FlatInProgramsSheet()
    private val inFeaturesProgramsPageSignIns = FlatInFeaturesNeedsOfSignIn()
    private val inFeaturesProjectPageFonsos = FlatFonso()
    private val inFeaturesProjectPagePage = FlatInProjectPage()
    private val inFeaturesProposalNowOverEnded = FlatInHiringEnded()
    private val inFeaturesQuotasComputerName = FlatComputerName()
    private val inFeaturesQuotasPageComputers = FlatInFeaturesQuotasComputer()
    private val inFeaturesQuotasPageList = FlatInQuotasPage()
    private val inFeaturesQuotasPageOpen = FlatInFeaturesOpenAccount()
    private val inFeaturesReachPageAt = FlatInFeaturesReachAt()
    private val inFeaturesReachPageGroup = FlatInReachGroupPage()
    private val inFeaturesReachPageIts = FlatInReachPage()
    private val inFeaturesReachPageOn = FlatComputerName()
    private val inFeaturesReachPageService = FlatInReachServicePage()
    private val inFeaturesRecoveryPageCardCardPage = FlatInFeaturesCardPage()
    private val inFeaturesRecoveryPageFileFilePage = FlatInFeaturesFilePage()
    private val inFeaturesRefusedMessageProgram = FlatInProgramsProgram()
    private val inFeaturesRestorePageCard = FlatInRestoreCard()
    private val inFeaturesRestorePageTrouble = FlatInCausesTrouble()
    private val inFeaturesRunPageBy = FlatInFeaturesStartedBy()
    private val inFeaturesRunPageComputer = FlatInFeaturesRunsOn()
    private val inFeaturesRunPageShown = FlatInRunShown()
    private val inFeaturesRunPageStands = FlatInRunStands()
    private val inFeaturesRunsOnName = FlatComputerName()
    private val inFeaturesRunsOnReach = FlatReach()
    private val inFeaturesSecretsFonsoFace = FlatFace()
    private val inFeaturesSecretsPageCantSign = FlatInApprovalNotHere()
    private val inFeaturesSecretsPageCantSignBeside = FlatPairOfComputerKeyAndInApprovalNotHere()
    private val inFeaturesSecretsPageComputers = FlatPairOfComputerKeyAndComputerName()
    private val inFeaturesSecretsPageFonsos = FlatInFeaturesSecretsFonso()
    private val inFeaturesSecretsPageList = FlatInSecretsPage()
    private val inFeaturesSecretsPageSavedPrograms = FlatInProgramsLine()
    private val inFeaturesSecretsPageSheet = FlatInSecretsSheet()
    private val inFeaturesSetupPageFace = FlatFace()
    private val inFeaturesSetupPageFaces = FlatInFeaturesFaceOf()
    private val inFeaturesSetupPageIts = FlatInSetupPage()
    private val inFeaturesSetupPageModels = FlatInFeaturesNameOfModel()
    private val inFeaturesSetupPageModelsTrouble = FlatInCausesTrouble()
    private val inFeaturesSetupPageOn = FlatComputerName()
    private val inFeaturesSetupPageRefused = FlatInFeaturesSetupRefused()
    private val inFeaturesSetupRefusedTrouble = FlatInCausesTrouble()
    private val inFeaturesShellsPageComputer = FlatComputerName()
    private val inFeaturesShellsPageLines = FlatInFeaturesLines()
    private val inFeaturesShellsPageList = FlatInShellsCommands()
    private val inFeaturesShellsPageShell = FlatInShellsShellPage()
    private val inFeaturesShellsPageTaken = FlatInFeaturesTaken()
    private val inFeaturesSignInsAtAccessPlace = FlatInSigninsPlace()
    private val inFeaturesSignInsAtComputersPlace = FlatInSigninsPlace()
    private val inFeaturesSignInsAtOnePlace = FlatInSigninsPlace()
    private val inFeaturesSignInsPageAccess = FlatInSigninsAccessPage()
    private val inFeaturesSignInsPageAt = FlatInFeaturesSignInsAt()
    private val inFeaturesSignInsPageFocus = FlatInSigninsPlace()
    private val inFeaturesSignInsPageLinkedServices = FlatInFeaturesLinkedServices()
    private val inFeaturesSignInsPageList = FlatInSigninsPage()
    private val inFeaturesSignInsPageOne = FlatInSigninsSignInPage()
    private val inFeaturesSignInsPageRow = FlatInSigninsRow()
    private val inFeaturesSignInsPageSheet = FlatInSigninsSheet()
    private val inFeaturesSignInsPageTroubles = FlatCauseOn()
    private val inFeaturesStartedByFace = FlatFace()
    private val inFeaturesStepsPieceSteps = FlatInContextStepRow()
    private val inFeaturesTakenWhat = FlatInFeaturesWhole()
    private val inFeaturesThreadsPageOpen = FlatInFeaturesOpenThread()
    private val inFeaturesThreadsPageOtherFace = FlatFace()
    private val inFeaturesThreadsPageThread = FlatInThreadsThreadPage()
    private val inFeaturesUnfinishedFileName = FlatComputerName()
    private val inFeaturesVerifyPageComputer = FlatComputerName()
    private val inFeaturesVerifyPageSaid = FlatInFeaturesLastWord()
    private val inFeaturesVerifyPageSheet = FlatInVerifySheet()
    private val inFeaturesWholeCopiedCopied = FlatInShellsCopied()
    private val inFeaturesWhomFace = FlatFace()
    private val inFeaturesWorkerPageAbout = FlatInFeaturesOpenWorker()
    private val inFeaturesWorkerPageComputer = FlatComputerName()
    private val inFeaturesWorkerPageControls = FlatInWorkerView()
    private val pairOfComputerKeyAndComputerNameSecond = FlatComputerName()
    private val pairOfComputerKeyAndInApprovalNotHereSecond = FlatInApprovalNotHere()
    private val pairOfComputerKeyAndInInstallAskedSecond = FlatInInstallAsked()
    private val pairOfComputerKeyAndInProgramsProgramSecond = FlatInProgramsProgram()
    private val pairOfFonsoIdAndFaceSecond = FlatFace()

    fun inFeaturesPage(from: FlatInFeaturesPage, last: PageOfFeatures? = null): PageOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesPageVariant.Programs -> PageOfFeatures.Programs(
            programsPage = inFeaturesProgramsPage(from.programsPage(inFeaturesPageProgramsProgramsPage), (last as? PageOfFeatures.Programs)?.programsPage),
        )
        FlatInFeaturesPageVariant.Run -> PageOfFeatures.Run(
            runPage = inFeaturesRunPage(from.runPage(inFeaturesPageRunRunPage), (last as? PageOfFeatures.Run)?.runPage),
        )
        FlatInFeaturesPageVariant.Budgets -> PageOfFeatures.Budgets(
            budgetsPage = inFeaturesBudgetsPage(from.budgetsPage(inFeaturesPageBudgetsBudgetsPage), (last as? PageOfFeatures.Budgets)?.budgetsPage),
        )
        FlatInFeaturesPageVariant.SignIns -> PageOfFeatures.SignIns(
            signInsPage = inFeaturesSignInsPage(from.signInsPage(inFeaturesPageSignInsSignInsPage), (last as? PageOfFeatures.SignIns)?.signInsPage),
        )
        FlatInFeaturesPageVariant.Secrets -> PageOfFeatures.Secrets(
            secretsPage = inFeaturesSecretsPage(from.secretsPage(inFeaturesPageSecretsSecretsPage), (last as? PageOfFeatures.Secrets)?.secretsPage),
        )
        FlatInFeaturesPageVariant.Shells -> PageOfFeatures.Shells(
            shellsPage = inFeaturesShellsPage(from.shellsPage(inFeaturesPageShellsShellsPage), (last as? PageOfFeatures.Shells)?.shellsPage),
        )
        FlatInFeaturesPageVariant.Verify -> PageOfFeatures.Verify(
            verifyPage = inFeaturesVerifyPage(from.verifyPage(inFeaturesPageVerifyVerifyPage), (last as? PageOfFeatures.Verify)?.verifyPage),
        )
        FlatInFeaturesPageVariant.Folders -> PageOfFeatures.Folders(
            foldersPage = inFeaturesFoldersPage(from.foldersPage(inFeaturesPageFoldersFoldersPage), (last as? PageOfFeatures.Folders)?.foldersPage),
        )
        FlatInFeaturesPageVariant.History -> PageOfFeatures.History(
            historyPage = inFeaturesHistoryPage(from.historyPage(inFeaturesPageHistoryHistoryPage), (last as? PageOfFeatures.History)?.historyPage),
        )
        FlatInFeaturesPageVariant.Profile -> PageOfFeatures.Profile(
            profilePage = inFeaturesProfilePage(from.profilePage(inFeaturesPageProfileProfilePage), (last as? PageOfFeatures.Profile)?.profilePage),
        )
        FlatInFeaturesPageVariant.Reach -> PageOfFeatures.Reach(
            reachPage = inFeaturesReachPage(from.reachPage(inFeaturesPageReachReachPage), (last as? PageOfFeatures.Reach)?.reachPage),
        )
        FlatInFeaturesPageVariant.Hiring -> PageOfFeatures.Hiring(
            hiringPage = inFeaturesHiringPage(from.hiringPage(inFeaturesPageHiringHiringPage), (last as? PageOfFeatures.Hiring)?.hiringPage),
        )
        FlatInFeaturesPageVariant.Setup -> PageOfFeatures.Setup(
            setupPage = inFeaturesSetupPage(from.setupPage(inFeaturesPageSetupSetupPage), (last as? PageOfFeatures.Setup)?.setupPage),
        )
        FlatInFeaturesPageVariant.Journey -> PageOfFeatures.Journey(
            journeyPage = inFeaturesJourneyPage(from.journeyPage(inFeaturesPageJourneyJourneyPage), (last as? PageOfFeatures.Journey)?.journeyPage),
        )
        FlatInFeaturesPageVariant.Automations -> PageOfFeatures.Automations(
            automationsPage = inFeaturesAutomationsPage(from.automationsPage(inFeaturesPageAutomationsAutomationsPage), (last as? PageOfFeatures.Automations)?.automationsPage),
        )
        FlatInFeaturesPageVariant.Project -> PageOfFeatures.Project(
            projectPage = inFeaturesProjectPage(from.projectPage(inFeaturesPageProjectProjectPage), (last as? PageOfFeatures.Project)?.projectPage),
        )
        FlatInFeaturesPageVariant.Makeup -> PageOfFeatures.Makeup(
            makeupPage = inFeaturesMakeupPage(from.makeupPage(inFeaturesPageMakeupMakeupPage), (last as? PageOfFeatures.Makeup)?.makeupPage),
        )
        FlatInFeaturesPageVariant.MakeupPreview -> PageOfFeatures.MakeupPreview(
            makeupPreviewPage = inFeaturesMakeupPreviewPage(from.makeupPreviewPage(inFeaturesPageMakeupPreviewMakeupPreviewPage), (last as? PageOfFeatures.MakeupPreview)?.makeupPreviewPage),
        )
        FlatInFeaturesPageVariant.Context -> PageOfFeatures.Context(
            contextPage = inFeaturesContextPage(from.contextPage(inFeaturesPageContextContextPage), (last as? PageOfFeatures.Context)?.contextPage),
        )
        FlatInFeaturesPageVariant.Notices -> PageOfFeatures.Notices(
            noticesPage = inFeaturesNoticesPage(from.noticesPage(inFeaturesPageNoticesNoticesPage), (last as? PageOfFeatures.Notices)?.noticesPage),
        )
        FlatInFeaturesPageVariant.Quotas -> PageOfFeatures.Quotas(
            quotasPage = inFeaturesQuotasPage(from.quotasPage(inFeaturesPageQuotasQuotasPage), (last as? PageOfFeatures.Quotas)?.quotasPage),
        )
        FlatInFeaturesPageVariant.Panel -> PageOfFeatures.Panel(
            panelPage = inFeaturesPanelPage(from.panelPage(inFeaturesPagePanelPanelPage), (last as? PageOfFeatures.Panel)?.panelPage),
        )
        FlatInFeaturesPageVariant.Catalog -> PageOfFeatures.Catalog(
            catalogPage = inFeaturesCatalogPage(from.catalogPage(inFeaturesPageCatalogCatalogPage), (last as? PageOfFeatures.Catalog)?.catalogPage),
        )
        FlatInFeaturesPageVariant.Connections -> PageOfFeatures.Connections(
            connectionsPage = inFeaturesConnectionsPage(from.connectionsPage(inFeaturesPageConnectionsConnectionsPage), (last as? PageOfFeatures.Connections)?.connectionsPage),
        )
        FlatInFeaturesPageVariant.Recovery -> PageOfFeatures.Recovery(
            recoveryPage = inFeaturesRecoveryPage(from.recoveryPage(inFeaturesPageRecoveryRecoveryPage), (last as? PageOfFeatures.Recovery)?.recoveryPage),
        )
        FlatInFeaturesPageVariant.Threads -> PageOfFeatures.Threads(
            threadsPage = inFeaturesThreadsPage(from.threadsPage(inFeaturesPageThreadsThreadsPage), (last as? PageOfFeatures.Threads)?.threadsPage),
        )
        FlatInFeaturesPageVariant.Artifacts -> PageOfFeatures.Artifacts(
            page = all.artifacts.inArtifactsPage(from.page(inFeaturesPageArtifactsPage), (last as? PageOfFeatures.Artifacts)?.page),
        )
        FlatInFeaturesPageVariant.Members -> PageOfFeatures.Members(
            membersPage = inFeaturesMembersPage(from.membersPage(inFeaturesPageMembersMembersPage), (last as? PageOfFeatures.Members)?.membersPage),
        )
        FlatInFeaturesPageVariant.Worker -> PageOfFeatures.Worker(
            workerPage = inFeaturesWorkerPage(from.workerPage(inFeaturesPageWorkerWorkerPage)),
        )
        FlatInFeaturesPageVariant.Restore -> PageOfFeatures.Restore(
            restorePage = inFeaturesRestorePage(from.restorePage(inFeaturesPageRestoreRestorePage), (last as? PageOfFeatures.Restore)?.restorePage),
        )
        else -> throw BadBytes("PageOfFeatures $variant")
    }

    fun inFeaturesProgramsPage(from: FlatInFeaturesProgramsPage, last: ProgramsPageOfFeatures? = null): ProgramsPageOfFeatures = ProgramsPageOfFeatures(
        cards = if (from.cardsSame()) before(last).cards else list(from.cardsLength()) { inFeaturesCardOfMessage(from.cards(inFeaturesProgramsPageCards, it)) },
        signIns = if (from.signInsSame()) before(last).signIns else list(from.signInsLength()) { inFeaturesNeedsOfSignIn(from.signIns(inFeaturesProgramsPageSignIns, it)) },
        sheet = from.sheet(inFeaturesProgramsPageSheet)?.let { all.programs.inProgramsSheet(it) },
        computers = if (from.computersSame()) before(last).computers else list(from.computersLength()) { pairOfComputerKeyAndComputerName(from.computers(inFeaturesProgramsPageComputers, it)) },
    )

    fun inFeaturesCardOfMessage(from: FlatInFeaturesCardOfMessage): CardOfMessageOfFeatures = CardOfMessageOfFeatures(
        id = CardIdOfPrograms(from.id()),
        card = all.programs.inProgramsCard(from.card(inFeaturesCardOfMessageCard)),
    )

    fun inFeaturesNeedsOfSignIn(from: FlatInFeaturesNeedsOfSignIn): NeedsOfSignInOfFeatures = NeedsOfSignInOfFeatures(
        computer = ComputerKey(from.computer()),
        signIn = from.signIn(),
        needs = all.programs.inProgramsNeeds(from.needs(inFeaturesNeedsOfSignInNeeds)),
    )

    fun inFeaturesRunPage(from: FlatInFeaturesRunPage, last: RunPageOfFeatures? = null): RunPageOfFeatures = RunPageOfFeatures(
        computer = from.computer(inFeaturesRunPageComputer)?.let { inFeaturesRunsOn(it) },
        by = from.by(inFeaturesRunPageBy)?.let { inFeaturesStartedBy(it) },
        stands = all.run.inRunStands(from.stands(inFeaturesRunPageStands)),
        shown = if (from.shownSame()) before(last).shown else from.shown(inFeaturesRunPageShown)?.let { all.run.inRunShown(it) },
    )

    fun inFeaturesRunsOn(from: FlatInFeaturesRunsOn): RunsOnOfFeatures = RunsOnOfFeatures(
        name = all.views.computerName(from.name(inFeaturesRunsOnName)),
        reach = all.views.reach(from.reach(inFeaturesRunsOnReach)),
    )

    fun inFeaturesStartedBy(from: FlatInFeaturesStartedBy): StartedByOfFeatures = StartedByOfFeatures(
        id = FonsoId(from.id()),
        name = from.name(),
        face = all.views.face(from.face(inFeaturesStartedByFace)),
    )

    fun inFeaturesBudgetsPage(from: FlatInFeaturesBudgetsPage, last: BudgetsPageOfFeatures? = null): BudgetsPageOfFeatures = BudgetsPageOfFeatures(
        page = if (from.pageSame()) before(last).page else all.budgets.inBudgetsPage(from.page(inFeaturesBudgetsPagePage)),
        check = if (from.checkSame()) before(last).check else all.budgets.inBudgetsCheckPage(from.check(inFeaturesBudgetsPageCheck)),
        faces = if (from.facesSame()) before(last).faces else list(from.facesLength()) { pairOfFonsoIdAndFace(from.faces(inFeaturesBudgetsPageFaces, it)) }.toMap(),
        computers = if (from.computersSame()) before(last).computers else list(from.computersLength()) { pairOfComputerKeyAndComputerName(from.computers(inFeaturesBudgetsPageComputers, it)) }.toMap(),
    )

    fun inFeaturesSignInsPage(from: FlatInFeaturesSignInsPage, last: SignInsPageOfFeatures? = null): SignInsPageOfFeatures = SignInsPageOfFeatures(
        at = inFeaturesSignInsAt(from.at(inFeaturesSignInsPageAt)),
        search = from.search(),
        list = if (from.listSame()) before(last).list else all.signins.inSigninsPage(from.list(inFeaturesSignInsPageList)),
        focus = from.focus(inFeaturesSignInsPageFocus)?.let { all.signins.inSigninsPlace(it) },
        row = if (from.rowSame()) before(last).row else from.row(inFeaturesSignInsPageRow)?.let { all.signins.inSigninsRow(it) },
        one = if (from.oneSame()) before(last).one else from.one(inFeaturesSignInsPageOne)?.let { all.signins.inSigninsSignInPage(it) },
        access = from.access(inFeaturesSignInsPageAccess)?.let { all.signins.inSigninsAccessPage(it) },
        sheet = if (from.sheetSame()) before(last).sheet else from.sheet(inFeaturesSignInsPageSheet)?.let { all.signins.inSigninsSheet(it) },
        linkedServices = from.linkedServices(inFeaturesSignInsPageLinkedServices)?.let { inFeaturesLinkedServices(it) },
        troubles = if (from.troublesSame()) before(last).troubles else list(from.troublesLength()) { all.feature.causeOn(from.troubles(inFeaturesSignInsPageTroubles, it)) },
    )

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

    fun inFeaturesLinkedServices(from: FlatInFeaturesLinkedServices): LinkedServicesOfFeatures = LinkedServicesOfFeatures(
        rows = list(from.rowsLength()) { all.connections.inConnectionsLinkedService(from.rows(inFeaturesLinkedServicesRows, it)) },
        status = all.connections.inConnectionsLinkedStatus(from.status()),
    )

    fun inFeaturesSecretsPage(from: FlatInFeaturesSecretsPage, last: SecretsPageOfFeatures? = null): SecretsPageOfFeatures = SecretsPageOfFeatures(
        list = if (from.listSame()) before(last).list else from.list(inFeaturesSecretsPageList)?.let { all.secrets.inSecretsPage(it) },
        search = from.search(),
        sheet = if (from.sheetSame()) before(last).sheet else from.sheet(inFeaturesSecretsPageSheet)?.let { all.secrets.inSecretsSheet(it) },
        fonsos = if (from.fonsosSame()) before(last).fonsos else list(from.fonsosLength()) { inFeaturesSecretsFonso(from.fonsos(inFeaturesSecretsPageFonsos, it)) },
        computers = if (from.computersSame()) before(last).computers else list(from.computersLength()) { pairOfComputerKeyAndComputerName(from.computers(inFeaturesSecretsPageComputers, it)) },
        cantSign = from.cantSign(inFeaturesSecretsPageCantSign)?.let { all.approval.inApprovalNotHere(it) },
        cantSignBeside = if (from.cantSignBesideSame()) before(last).cantSignBeside else list(from.cantSignBesideLength()) { pairOfComputerKeyAndInApprovalNotHere(from.cantSignBeside(inFeaturesSecretsPageCantSignBeside, it)) },
        savedPrograms = if (from.savedProgramsSame()) before(last).savedPrograms else list(from.savedProgramsLength()) { all.programs.inProgramsLine(from.savedPrograms(inFeaturesSecretsPageSavedPrograms, it)) },
    )

    fun inFeaturesSecretsFonso(from: FlatInFeaturesSecretsFonso): SecretsFonsoOfFeatures = SecretsFonsoOfFeatures(
        id = FonsoId(from.id()),
        name = from.name(),
        project = from.project(),
        face = all.views.face(from.face(inFeaturesSecretsFonsoFace)),
    )

    fun inFeaturesShellsPage(from: FlatInFeaturesShellsPage, last: ShellsPageOfFeatures? = null): ShellsPageOfFeatures = ShellsPageOfFeatures(
        computer = from.computer(inFeaturesShellsPageComputer)?.let { all.views.computerName(it) },
        list = if (from.listSame()) before(last).list else from.list(inFeaturesShellsPageList)?.let { all.shells.inShellsCommands(it) },
        shell = from.shell(inFeaturesShellsPageShell)?.let { all.shells.inShellsShellPage(it) },
        lines = if (from.linesSame()) before(last).lines else from.lines(inFeaturesShellsPageLines)?.let { inFeaturesLines(it) },
        taken = from.taken(inFeaturesShellsPageTaken)?.let { inFeaturesTaken(it) },
    )

    fun inFeaturesLines(from: FlatInFeaturesLines): LinesOfFeatures = LinesOfFeatures(
        part = inFeaturesPart(from.part(inFeaturesLinesPart)),
        lines = all.shells.inShellsStepLines(from.lines(inFeaturesLinesLines)),
    )

    fun inFeaturesPart(from: FlatInFeaturesPart): PartOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesPartVariant.End -> PartOfFeatures.End
        FlatInFeaturesPartVariant.From -> PartOfFeatures.From(number = from.number())
        FlatInFeaturesPartVariant.Before -> PartOfFeatures.Before(number = from.number())
        else -> throw BadBytes("PartOfFeatures $variant")
    }

    fun inFeaturesTaken(from: FlatInFeaturesTaken): TakenOfFeatures = TakenOfFeatures(
        nth = from.nth(),
        what = inFeaturesWhole(from.what(inFeaturesTakenWhat)),
    )

    fun inFeaturesWhole(from: FlatInFeaturesWhole): WholeOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesWholeVariant.Copied -> WholeOfFeatures.Copied(
            copied = all.shells.inShellsCopied(from.copied(inFeaturesWholeCopiedCopied)),
        )
        FlatInFeaturesWholeVariant.Shared -> WholeOfFeatures.Shared(text = from.text())
        else -> throw BadBytes("WholeOfFeatures $variant")
    }

    fun inFeaturesVerifyPage(from: FlatInFeaturesVerifyPage, last: VerifyPageOfFeatures? = null): VerifyPageOfFeatures = VerifyPageOfFeatures(
        sheet = if (from.sheetSame()) before(last).sheet else from.sheet(inFeaturesVerifyPageSheet)?.let { all.verify.inVerifySheet(it, last?.sheet) },
        computer = from.computer(inFeaturesVerifyPageComputer)?.let { all.views.computerName(it) },
        said = from.said(inFeaturesVerifyPageSaid)?.let { inFeaturesLastWord(it) },
    )

    fun inFeaturesLastWord(from: FlatInFeaturesLastWord): LastWordOfFeatures = LastWordOfFeatures(
        nth = from.nth(),
        computer = from.computer(inFeaturesLastWordComputer)?.let { all.views.computerName(it) },
        what = all.verify.inVerifySaid(from.what()),
    )

    fun inFeaturesFoldersPage(from: FlatInFeaturesFoldersPage, last: FoldersPageOfFeatures? = null): FoldersPageOfFeatures = FoldersPageOfFeatures(
        on = all.views.computerName(from.on(inFeaturesFoldersPageOn)),
        isStarting = from.isStarting(),
        its = if (from.itsSame()) before(last).its else all.folders.inFoldersPage(from.its(inFeaturesFoldersPageIts), last?.its),
    )

    fun inFeaturesHistoryPage(from: FlatInFeaturesHistoryPage, last: HistoryPageOfFeatures? = null): HistoryPageOfFeatures = HistoryPageOfFeatures(
        its = if (from.itsSame()) before(last).its else all.history.inHistoryPage(from.its(inFeaturesHistoryPageIts), last?.its),
        answer = if (from.answerSame()) before(last).answer else from.answer(inFeaturesHistoryPageAnswer)?.let { inFeaturesOpenAnswer(it) },
        question = from.question(inFeaturesHistoryPageQuestion)?.let { all.history.inHistoryQuestion(it) },
        faces = if (from.facesSame()) before(last).faces else list(from.facesLength()) { inFeaturesFaceOf(from.faces(inFeaturesHistoryPageFaces, it)) },
        troubles = if (from.troublesSame()) before(last).troubles else list(from.troublesLength()) { all.feature.causeOn(from.troubles(inFeaturesHistoryPageTroubles, it)) },
    )

    fun inFeaturesOpenAnswer(from: FlatInFeaturesOpenAnswer): OpenAnswerOfFeatures = OpenAnswerOfFeatures(
        its = all.history.inHistoryAnswer(from.its(inFeaturesOpenAnswerIts)),
        face = from.face(inFeaturesOpenAnswerFace)?.let { all.views.face(it) },
    )

    fun inFeaturesFaceOf(from: FlatInFeaturesFaceOf): FaceOfOfFeatures = FaceOfOfFeatures(
        fonso = FonsoId(from.fonso()),
        face = all.views.face(from.face(inFeaturesFaceOfFace)),
    )

    fun inFeaturesProfilePage(from: FlatInFeaturesProfilePage, last: ProfilePageOfFeatures? = null): ProfilePageOfFeatures = ProfilePageOfFeatures(
        its = if (from.itsSame()) before(last).its else all.profile.inProfilePage(from.its(inFeaturesProfilePageIts)),
        known = if (from.knownSame()) before(last).known else from.known(inFeaturesProfilePageKnown)?.let { all.profile.inProfileKnown(it) },
    )

    fun inFeaturesReachPage(from: FlatInFeaturesReachPage, last: ReachPageOfFeatures? = null): ReachPageOfFeatures = ReachPageOfFeatures(
        on = all.views.computerName(from.on(inFeaturesReachPageOn)),
        isStarting = from.isStarting(),
        at = inFeaturesReachAt(from.at(inFeaturesReachPageAt)),
        its = if (from.itsSame()) before(last).its else all.reach.inReachPage(from.its(inFeaturesReachPageIts), last?.its),
        service = if (from.serviceSame()) before(last).service else from.service(inFeaturesReachPageService)?.let { all.reach.inReachServicePage(it, last?.service) },
        group = if (from.groupSame()) before(last).group else from.group(inFeaturesReachPageGroup)?.let { all.reach.inReachGroupPage(it, last?.group) },
    )

    fun inFeaturesReachAt(from: FlatInFeaturesReachAt): ReachAtOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesReachAtVariant.Services -> ReachAtOfFeatures.Services
        FlatInFeaturesReachAtVariant.Service -> ReachAtOfFeatures.Service(service = from.service())
        FlatInFeaturesReachAtVariant.Group -> ReachAtOfFeatures.Group(service = from.service(), group = from.group())
        else -> throw BadBytes("ReachAtOfFeatures $variant")
    }

    fun inFeaturesHiringPage(from: FlatInFeaturesHiringPage, last: HiringPageOfFeatures? = null): HiringPageOfFeatures = HiringPageOfFeatures(
        at = inFeaturesHiringAt(from.at(inFeaturesHiringPageAt), last?.at),
        hires = if (from.hiresSame()) before(last).hires else list(from.hiresLength()) { inFeaturesHireOf(from.hires(inFeaturesHiringPageHires, it)) },
        faces = if (from.facesSame()) before(last).faces else list(from.facesLength()) { inFeaturesFaceOf(from.faces(inFeaturesHiringPageFaces, it)) },
        refused = from.refused(inFeaturesHiringPageRefused)?.let { all.causes.inCausesTrouble(it) },
    )

    fun inFeaturesHiringAt(from: FlatInFeaturesHiringAt, last: HiringAtOfFeatures? = null): HiringAtOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesHiringAtVariant.Places -> HiringAtOfFeatures.Places(
            placesPage = if (from.placesPageSame()) before((last as? HiringAtOfFeatures.Places)).placesPage else inFeaturesPlacesPage(from.placesPage(inFeaturesHiringAtPlacesPlacesPage)),
        )
        FlatInFeaturesHiringAtVariant.Proposal -> HiringAtOfFeatures.Proposal(
            proposal = inFeaturesProposalNow(from.proposal(inFeaturesHiringAtProposalProposal)),
        )
        FlatInFeaturesHiringAtVariant.Form -> HiringAtOfFeatures.Form(
            form = if (from.formSame()) before((last as? HiringAtOfFeatures.Form)).form else all.hiring.inHiringFormPage(from.form(inFeaturesHiringAtFormForm)),
            creature = all.views.face(from.creature(inFeaturesHiringAtFormCreature)),
            models = inFeaturesReadNow(from.models()),
            modelsTrouble = from.modelsTrouble(inFeaturesHiringAtFormModelsTrouble)?.let { all.causes.inCausesTrouble(it) },
            computer = ComputerKey(from.computer()),
            saved = SavedForm(bytes(from.savedAsByteBuffer())),
        )
        FlatInFeaturesHiringAtVariant.Hire -> HiringAtOfFeatures.Hire(
            hire = from.hire(inFeaturesHiringAtHireHire)?.let { inFeaturesHireOf(it) },
        )
        else -> throw BadBytes("HiringAtOfFeatures $variant")
    }

    fun inFeaturesPlacesPage(from: FlatInFeaturesPlacesPage): PlacesPageOfFeatures = PlacesPageOfFeatures(
        rows = list(from.rowsLength()) { all.hiring.inHiringPlaceRow(from.rows(inFeaturesPlacesPageRows, it)) },
        computers = list(from.computersLength()) { inFeaturesComputerOfPlaces(from.computers(inFeaturesPlacesPageComputers, it)) },
    )

    fun inFeaturesComputerOfPlaces(from: FlatInFeaturesComputerOfPlaces): ComputerOfPlacesOfFeatures = ComputerOfPlacesOfFeatures(
        key = ComputerKey(from.key()),
        name = all.views.computerName(from.name(inFeaturesComputerOfPlacesName)),
        read = inFeaturesReadNow(from.read()),
        cannotHire = from.cannotHire(),
    )

    fun inFeaturesReadNow(number: Int): ReadNowOfFeatures = ReadNowOfFeatures.entries[number]

    fun inFeaturesProposalNow(from: FlatInFeaturesProposalNow): ProposalNowOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesProposalNowVariant.Reading -> ProposalNowOfFeatures.Reading(now = inFeaturesReadNow(from.now()))
        FlatInFeaturesProposalNowVariant.Over -> ProposalNowOfFeatures.Over(
            ended = all.hiring.inHiringEnded(from.ended(inFeaturesProposalNowOverEnded)),
        )
        FlatInFeaturesProposalNowVariant.Cannot -> ProposalNowOfFeatures.Cannot(why = all.hiring.inHiringCannotHire(from.why()))
        FlatInFeaturesProposalNowVariant.NotAHire -> ProposalNowOfFeatures.NotAHire
        else -> throw BadBytes("ProposalNowOfFeatures $variant")
    }

    fun inFeaturesHireOf(from: FlatInFeaturesHireOf): HireOfOfFeatures = HireOfOfFeatures(
        key = from.key(),
        on = all.views.computerName(from.on(inFeaturesHireOfOn)),
        page = all.hiring.inHiringHirePage(from.page(inFeaturesHireOfPage)),
    )

    fun inFeaturesSetupPage(from: FlatInFeaturesSetupPage, last: SetupPageOfFeatures? = null): SetupPageOfFeatures = SetupPageOfFeatures(
        place = all.setup.inSetupPlace(from.place()),
        name = from.name(),
        face = all.views.face(from.face(inFeaturesSetupPageFace)),
        on = from.on(inFeaturesSetupPageOn)?.let { all.views.computerName(it) },
        isStarting = from.isStarting(),
        its = if (from.itsSame()) before(last).its else from.its(inFeaturesSetupPageIts)?.let { all.setup.inSetupPage(it, last?.its) },
        faces = if (from.facesSame()) before(last).faces else list(from.facesLength()) { inFeaturesFaceOf(from.faces(inFeaturesSetupPageFaces, it)) },
        models = if (from.modelsSame()) before(last).models else list(from.modelsLength()) { inFeaturesNameOfModel(from.models(inFeaturesSetupPageModels, it)) },
        modelsTrouble = from.modelsTrouble(inFeaturesSetupPageModelsTrouble)?.let { all.causes.inCausesTrouble(it) },
        refused = if (from.refusedSame()) before(last).refused else list(from.refusedLength()) { inFeaturesSetupRefused(from.refused(inFeaturesSetupPageRefused, it)) },
    )

    fun inFeaturesNameOfModel(from: FlatInFeaturesNameOfModel): NameOfModelOfFeatures = NameOfModelOfFeatures(
        id = from.id(),
        name = from.name(),
    )

    fun inFeaturesSetupRefused(from: FlatInFeaturesSetupRefused): SetupRefusedOfFeatures = SetupRefusedOfFeatures(
        of = all.setup.inSetupRefused(from.of()),
        trouble = all.causes.inCausesTrouble(from.trouble(inFeaturesSetupRefusedTrouble)),
    )

    fun inFeaturesJourneyPage(from: FlatInFeaturesJourneyPage, last: JourneyPageOfFeatures? = null): JourneyPageOfFeatures = JourneyPageOfFeatures(
        name = from.name(),
        its = if (from.itsSame()) before(last).its else all.journey.inJourneyPage(from.its(inFeaturesJourneyPageIts), last?.its),
    )

    fun inFeaturesAutomationsPage(from: FlatInFeaturesAutomationsPage, last: AutomationsPageOfFeatures? = null): AutomationsPageOfFeatures = AutomationsPageOfFeatures(
        view = all.automations.inAutomationsView(from.view(inFeaturesAutomationsPageView)),
        lines = if (from.linesSame()) before(last).lines else list(from.linesLength()) { all.automations.inAutomationsLine(from.lines(inFeaturesAutomationsPageLines, it)) },
        facts = if (from.factsSame()) before(last).facts else all.automations.inAutomationsFacts(from.facts(inFeaturesAutomationsPageFacts), last?.facts),
        sheet = if (from.sheetSame()) before(last).sheet else from.sheet(inFeaturesAutomationsPageSheet)?.let { all.automations.inAutomationsSheet(it, last?.sheet) },
        longestSearch = from.longestSearch(),
        fonsos = if (from.fonsosSame()) before(last).fonsos else list(from.fonsosLength()) { all.feature.fonso(from.fonsos(inFeaturesAutomationsPageFonsos, it)) },
    )

    fun inFeaturesProjectPage(from: FlatInFeaturesProjectPage, last: ProjectPageOfFeatures? = null): ProjectPageOfFeatures = ProjectPageOfFeatures(
        page = if (from.pageSame()) before(last).page else all.project.inProjectPage(from.page(inFeaturesProjectPagePage)),
        mark = from.mark(),
        fonsos = if (from.fonsosSame()) before(last).fonsos else list(from.fonsosLength()) { all.feature.fonso(from.fonsos(inFeaturesProjectPageFonsos, it)) },
    )

    fun inFeaturesMakeupPage(from: FlatInFeaturesMakeupPage, last: MakeupPageOfFeatures? = null): MakeupPageOfFeatures = MakeupPageOfFeatures(
        fonso = inFeaturesWhom(from.fonso(inFeaturesMakeupPageFonso)),
        persona = from.persona(inFeaturesMakeupPagePersona)?.let { all.wire.personaInfo(it) },
        personaChange = from.personaChange(inFeaturesMakeupPagePersonaChange)?.let { all.makeup.inMakeupPersonaChange(it) },
        computer = from.computer(inFeaturesMakeupPageComputer)?.let { inFeaturesMadeOn(it) },
        summary = from.summary(inFeaturesMakeupPageSummary)?.let { all.makeup.inMakeupSummary(it) },
        frame = if (from.frameSame()) before(last).frame else from.frame(inFeaturesMakeupPageFrame)?.let { all.makeup.inMakeupFrame(it) },
        rows = if (from.rowsSame()) before(last).rows else from.rows(inFeaturesMakeupPageRows)?.let { all.makeup.inMakeupPage(it) },
        tool = from.tool(inFeaturesMakeupPageTool)?.let { inFeaturesOpenTool(it, last?.tool) },
        bar = if (from.barSame()) before(last).bar else from.bar(inFeaturesMakeupPageBar)?.let { all.makeup.inMakeupBar(it) },
        sheet = if (from.sheetSame()) before(last).sheet else from.sheet(inFeaturesMakeupPageSheet)?.let { all.makeup.inMakeupSignSheet(it) },
        cannotSign = from.cannotSign(inFeaturesMakeupPageCannotSign)?.let { all.approval.inApprovalNotHere(it) },
        running = if (from.runningSame()) before(last).running else list(from.runningLength()) { all.automations.inAutomationsCard(from.running(inFeaturesMakeupPageRunning, it)) },
        owners = if (from.ownersSame()) before(last).owners else list(from.ownersLength()) { inFeaturesWhom(from.owners(inFeaturesMakeupPageOwners, it)) },
        refused = if (from.refusedSame()) before(last).refused else list(from.refusedLength()) { inFeaturesMakeupRefused(from.refused(inFeaturesMakeupPageRefused, it)) },
        draft = from.draftAsByteBuffer()?.let { bytes(it) },
    )

    fun inFeaturesWhom(from: FlatInFeaturesWhom): WhomOfFeatures = WhomOfFeatures(
        id = FonsoId(from.id()),
        name = from.name(),
        face = all.views.face(from.face(inFeaturesWhomFace)),
    )

    fun inFeaturesMadeOn(from: FlatInFeaturesMadeOn): MadeOnOfFeatures = MadeOnOfFeatures(
        name = all.views.computerName(from.name(inFeaturesMadeOnName)),
        reach = all.views.reach(from.reach(inFeaturesMadeOnReach)),
    )

    fun inFeaturesOpenTool(from: FlatInFeaturesOpenTool, last: OpenToolOfFeatures? = null): OpenToolOfFeatures = OpenToolOfFeatures(
        tag = from.tag(),
        page = if (from.pageSame()) before(last).page else from.page(inFeaturesOpenToolPage)?.let { all.makeup.inMakeupToolPage(it) },
    )

    fun inFeaturesMakeupRefused(from: FlatInFeaturesMakeupRefused): MakeupRefusedOfFeatures = MakeupRefusedOfFeatures(
        at = all.makeup.inMakeupRefusedAt(from.at(inFeaturesMakeupRefusedAt)),
        trouble = all.causes.inCausesTrouble(from.trouble(inFeaturesMakeupRefusedTrouble)),
    )

    fun inFeaturesMakeupPreviewPage(from: FlatInFeaturesMakeupPreviewPage, last: MakeupPreviewPageOfFeatures? = null): MakeupPreviewPageOfFeatures = MakeupPreviewPageOfFeatures(
        computer = from.computer(inFeaturesMakeupPreviewPageComputer)?.let { all.views.computerName(it) },
        persona = from.persona(inFeaturesMakeupPreviewPagePersona)?.let { all.wire.personaInfo(it) },
        tab = all.makeup.inMakeupPreviewTab(from.tab()),
        state = inFeaturesPreviewState(from.state()),
        rows = if (from.rowsSame()) before(last).rows else from.rows(inFeaturesMakeupPreviewPageRows)?.let { all.makeup.inMakeupPage(it) },
    )

    fun inFeaturesPreviewState(number: Int): PreviewStateOfFeatures = PreviewStateOfFeatures.entries[number]

    fun inFeaturesContextPage(from: FlatInFeaturesContextPage, last: ContextPageOfFeatures? = null): ContextPageOfFeatures = ContextPageOfFeatures(
        fonso = inFeaturesContextOf(from.fonso(inFeaturesContextPageFonso)),
        on = from.on(inFeaturesContextPageOn)?.let { inFeaturesContextOn(it) },
        isStarting = from.isStarting(),
        shown = inFeaturesContextShown(from.shown(inFeaturesContextPageShown), last?.shown),
    )

    fun inFeaturesContextOf(from: FlatInFeaturesContextOf): ContextOfOfFeatures = ContextOfOfFeatures(
        id = FonsoId(from.id()),
        name = from.name(),
        face = all.views.face(from.face(inFeaturesContextOfFace)),
    )

    fun inFeaturesContextOn(from: FlatInFeaturesContextOn): ContextOnOfFeatures = ContextOnOfFeatures(
        name = all.views.computerName(from.name(inFeaturesContextOnName)),
        reach = all.views.reach(from.reach(inFeaturesContextOnReach)),
    )

    fun inFeaturesContextShown(from: FlatInFeaturesContextShown, last: ContextShownOfFeatures? = null): ContextShownOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesContextShownVariant.Tab -> ContextShownOfFeatures.Tab(
            contextTab = inFeaturesContextTab(from.contextTab(inFeaturesContextShownTabContextTab), (last as? ContextShownOfFeatures.Tab)?.contextTab),
        )
        FlatInFeaturesContextShownVariant.Panel -> ContextShownOfFeatures.Panel(
            panelFills = if (from.panelFillsSame()) before((last as? ContextShownOfFeatures.Panel)).panelFills else all.context.inContextPanelFills(from.panelFills(inFeaturesContextShownPanelPanelFills)),
        )
        else -> throw BadBytes("ContextShownOfFeatures $variant")
    }

    fun inFeaturesContextTab(from: FlatInFeaturesContextTab, last: ContextTabOfFeatures? = null): ContextTabOfFeatures = ContextTabOfFeatures(
        steps = if (from.stepsSame()) before(last).steps else list(from.stepsLength()) { inFeaturesStepsPiece(from.steps(inFeaturesContextTabSteps, it)) },
        facts = if (from.factsSame()) before(last).facts else all.context.inContextFacts(from.facts(inFeaturesContextTabFacts), last?.facts),
        heardAt = if (from.hasHeardAt()) from.heardAt() else null,
    )

    fun inFeaturesStepsPiece(from: FlatInFeaturesStepsPiece): StepsPieceOfFeatures = StepsPieceOfFeatures(
        steps = list(from.stepsLength()) { all.context.inContextStepRow(from.steps(inFeaturesStepsPieceSteps, it)) },
    )

    fun inFeaturesNoticesPage(from: FlatInFeaturesNoticesPage, last: NoticesPageOfFeatures? = null): NoticesPageOfFeatures = NoticesPageOfFeatures(
        its = if (from.itsSame()) before(last).its else all.notices.inNoticesPage(from.its(inFeaturesNoticesPageIts), last?.its),
        faces = if (from.facesSame()) before(last).faces else list(from.facesLength()) { inFeaturesFaceOf(from.faces(inFeaturesNoticesPageFaces, it)) },
    )

    fun inFeaturesQuotasPage(from: FlatInFeaturesQuotasPage, last: QuotasPageOfFeatures? = null): QuotasPageOfFeatures = QuotasPageOfFeatures(
        list = if (from.listSame()) before(last).list else all.quotas.inQuotasPage(from.list(inFeaturesQuotasPageList)),
        open = from.open(inFeaturesQuotasPageOpen)?.let { inFeaturesOpenAccount(it, last?.open) },
        computers = if (from.computersSame()) before(last).computers else list(from.computersLength()) { inFeaturesQuotasComputer(from.computers(inFeaturesQuotasPageComputers, it)) },
    )

    fun inFeaturesOpenAccount(from: FlatInFeaturesOpenAccount, last: OpenAccountOfFeatures? = null): OpenAccountOfFeatures = OpenAccountOfFeatures(
        key = all.quotas.inQuotasAccountKey(from.key(inFeaturesOpenAccountKey)),
        page = if (from.pageSame()) before(last).page else from.page(inFeaturesOpenAccountPage)?.let { all.quotas.inQuotasAccountPage(it) },
    )

    fun inFeaturesQuotasComputer(from: FlatInFeaturesQuotasComputer): QuotasComputerOfFeatures = QuotasComputerOfFeatures(
        key = ComputerKey(from.key()),
        name = all.views.computerName(from.name(inFeaturesQuotasComputerName)),
    )

    fun inFeaturesPanelPage(from: FlatInFeaturesPanelPage, last: PanelPageOfFeatures? = null): PanelPageOfFeatures = PanelPageOfFeatures(
        fonso = FonsoId(from.fonso()),
        name = from.name(),
        face = all.views.face(from.face(inFeaturesPanelPageFace)),
        on = from.on(inFeaturesPanelPageOn)?.let { all.views.computerName(it) },
        its = if (from.itsSame()) before(last).its else all.panel.inPanelPage(from.its(inFeaturesPanelPageIts), last?.its),
        trouble = from.trouble(inFeaturesPanelPageTrouble)?.let { all.causes.inCausesTrouble(it) },
    )

    fun inFeaturesCatalogPage(from: FlatInFeaturesCatalogPage, last: CatalogPageOfFeatures? = null): CatalogPageOfFeatures = CatalogPageOfFeatures(
        list = if (from.listSame()) before(last).list else all.catalog.inCatalogList(from.list(inFeaturesCatalogPageList)),
        `package` = if (from.packageItSame()) before(last).`package` else from.packageIt(inFeaturesCatalogPagePackageIt)?.let { inFeaturesPackagePage(it, last?.`package`) },
        sheet = if (from.sheetSame()) before(last).sheet else from.sheet(inFeaturesCatalogPageSheet)?.let { all.install.inInstallPage(it, last?.sheet) },
        text = if (from.textSame()) before(last).text else from.text(inFeaturesCatalogPageText)?.let { all.install.inInstallText(it) },
        pictures = if (from.picturesSame()) before(last).pictures else list(from.picturesLength()) { inFeaturesPackagePicture(from.pictures(inFeaturesCatalogPagePictures, it)) },
        faces = if (from.facesSame()) before(last).faces else list(from.facesLength()) { pairOfFonsoIdAndFace(from.faces(inFeaturesCatalogPageFaces, it)) },
        computers = if (from.computersSame()) before(last).computers else list(from.computersLength()) { pairOfComputerKeyAndComputerName(from.computers(inFeaturesCatalogPageComputers, it)) },
    )

    fun inFeaturesPackagePage(from: FlatInFeaturesPackagePage, last: PackagePageOfFeatures? = null): PackagePageOfFeatures = PackagePageOfFeatures(
        id = all.catalog.inCatalogPackageId(from.id(inFeaturesPackagePageId)),
        its = from.its(inFeaturesPackagePageIts)?.let { all.catalog.inCatalogPackage(it, last?.its) },
        review = from.review(inFeaturesPackagePageReview)?.let { all.install.inInstallAsked(it) },
        approvals = list(from.approvalsLength()) { pairOfComputerKeyAndInInstallAsked(from.approvals(inFeaturesPackagePageApprovals, it)) },
        underWay = list(from.underWayLength()) { all.install.inInstallUnderWay(from.underWay(inFeaturesPackagePageUnderWay, it)) },
    )

    fun inFeaturesPackagePicture(from: FlatInFeaturesPackagePicture): PackagePictureOfFeatures = PackagePictureOfFeatures(
        digest = from.digest(),
        bytes = bytes(from.bytesAsByteBuffer()),
    )

    fun inFeaturesConnectionsPage(from: FlatInFeaturesConnectionsPage, last: ConnectionsPageOfFeatures? = null): ConnectionsPageOfFeatures = ConnectionsPageOfFeatures(
        at = inFeaturesConnectionsAt(from.at(inFeaturesConnectionsPageAt)),
        list = if (from.listSame()) before(last).list else all.connections.inConnectionsListPage(from.list(inFeaturesConnectionsPageList)),
        one = if (from.oneSame()) before(last).one else from.one(inFeaturesConnectionsPageOne)?.let { all.connections.inConnectionsConnectionPage(it) },
        tools = if (from.toolsSame()) before(last).tools else from.tools(inFeaturesConnectionsPageTools)?.let { all.connections.inConnectionsToolsPage(it) },
        history = if (from.historySame()) before(last).history else from.history(inFeaturesConnectionsPageHistory)?.let { all.connections.inConnectionsHistoryPage(it) },
        draft = if (from.draftSame()) before(last).draft else from.draft(inFeaturesConnectionsPageDraft)?.let { all.connections.inConnectionsDraftPage(it) },
        oneUse = if (from.oneUseSame()) before(last).oneUse else from.oneUse(inFeaturesConnectionsPageOneUse)?.let { all.connections.inConnectionsUsePage(it) },
        isChanging = from.isChanging(),
        isAdding = from.isAdding(),
        faces = if (from.facesSame()) before(last).faces else list(from.facesLength()) { inFeaturesFaceOf(from.faces(inFeaturesConnectionsPageFaces, it)) },
    )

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

    fun inFeaturesRecoveryPage(from: FlatInFeaturesRecoveryPage, last: RecoveryPageOfFeatures? = null): RecoveryPageOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesRecoveryPageVariant.Card -> RecoveryPageOfFeatures.Card(
            cardPage = inFeaturesCardPage(from.cardPage(inFeaturesRecoveryPageCardCardPage)),
        )
        FlatInFeaturesRecoveryPageVariant.File -> RecoveryPageOfFeatures.File(
            filePage = inFeaturesFilePage(from.filePage(inFeaturesRecoveryPageFileFilePage), (last as? RecoveryPageOfFeatures.File)?.filePage),
        )
        else -> throw BadBytes("RecoveryPageOfFeatures $variant")
    }

    fun inFeaturesCardPage(from: FlatInFeaturesCardPage): CardPageOfFeatures = CardPageOfFeatures(
        computer = ComputerKey(from.computer()),
        name = from.name(inFeaturesCardPageName)?.let { all.views.computerName(it) },
        card = from.card(),
        now = inFeaturesCardNow(from.now(inFeaturesCardPageNow)),
    )

    fun inFeaturesCardNow(from: FlatInFeaturesCardNow): CardNowOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesCardNowVariant.Reading -> CardNowOfFeatures.Reading
        FlatInFeaturesCardNowVariant.NotRead -> CardNowOfFeatures.NotRead
        FlatInFeaturesCardNowVariant.NoLongerOpen -> CardNowOfFeatures.NoLongerOpen
        FlatInFeaturesCardNowVariant.Is -> CardNowOfFeatures.Is(making = inFeaturesMakingNow(from.making(inFeaturesCardNowIsMaking)))
        else -> throw BadBytes("CardNowOfFeatures $variant")
    }

    fun inFeaturesMakingNow(from: FlatInFeaturesMakingNow): MakingNowOfFeatures = MakingNowOfFeatures(
        page = all.recovery.inRecoveryPage(from.page(inFeaturesMakingNowPage)),
        shortKey = from.shortKey(),
        passkey = from.passkey(),
        remedy = from.remedy(inFeaturesMakingNowRemedy)?.let { all.views.computerName(it) },
    )

    fun inFeaturesFilePage(from: FlatInFeaturesFilePage, last: FilePageOfFeatures? = null): FilePageOfFeatures = FilePageOfFeatures(
        opening = all.recovery.inRecoveryOpeningPage(from.opening(inFeaturesFilePageOpening)),
        unfinished = if (from.unfinishedSame()) before(last).unfinished else list(from.unfinishedLength()) { inFeaturesUnfinishedFile(from.unfinished(inFeaturesFilePageUnfinished, it)) },
    )

    fun inFeaturesUnfinishedFile(from: FlatInFeaturesUnfinishedFile): UnfinishedFileOfFeatures = UnfinishedFileOfFeatures(
        computer = ComputerKey(from.computer()),
        name = from.name(inFeaturesUnfinishedFileName)?.let { all.views.computerName(it) },
        card = from.card(),
        since = from.since(),
        hasFile = from.hasFile(),
        shortKey = from.shortKey(),
    )

    fun inFeaturesThreadsPage(from: FlatInFeaturesThreadsPage, last: ThreadsPageOfFeatures? = null): ThreadsPageOfFeatures = ThreadsPageOfFeatures(
        open = inFeaturesOpenThread(from.open(inFeaturesThreadsPageOpen)),
        name = from.name(),
        otherName = from.otherName(),
        otherFace = all.views.face(from.otherFace(inFeaturesThreadsPageOtherFace)),
        fromAlternate = from.fromAlternate(),
        thread = all.threads.inThreadsThreadPage(from.thread(inFeaturesThreadsPageThread), last?.thread),
    )

    fun inFeaturesOpenThread(from: FlatInFeaturesOpenThread): OpenThreadOfFeatures = OpenThreadOfFeatures(
        fonso = FonsoId(from.fonso()),
        other = FonsoId(from.other()),
        computer = ComputerKey(from.computer()),
        message = from.message(),
    )

    fun inFeaturesMembersPage(from: FlatInFeaturesMembersPage, last: MembersPageOfFeatures? = null): MembersPageOfFeatures = MembersPageOfFeatures(
        its = if (from.itsSame()) before(last).its else all.members.inMembersPage(from.its(inFeaturesMembersPageIts)),
        computers = if (from.computersSame()) before(last).computers else list(from.computersLength()) { inFeaturesMembersComputer(from.computers(inFeaturesMembersPageComputers, it)) },
        faces = if (from.facesSame()) before(last).faces else list(from.facesLength()) { inFeaturesFaceOf(from.faces(inFeaturesMembersPageFaces, it)) },
        trouble = if (from.hasTrouble()) all.views.boardTrouble(from.trouble()) else null,
        refused = from.refused(inFeaturesMembersPageRefused)?.let { all.causes.inCausesTrouble(it) },
        repairRefused = from.repairRefused(inFeaturesMembersPageRepairRefused)?.let { all.causes.inCausesTrouble(it) },
    )

    fun inFeaturesMembersComputer(from: FlatInFeaturesMembersComputer): MembersComputerOfFeatures = MembersComputerOfFeatures(
        key = ComputerKey(from.key()),
        name = all.views.computerName(from.name(inFeaturesMembersComputerName)),
        reach = all.views.reach(from.reach(inFeaturesMembersComputerReach)),
    )

    fun inFeaturesWorkerPage(from: FlatInFeaturesWorkerPage): WorkerPageOfFeatures = WorkerPageOfFeatures(
        about = inFeaturesOpenWorker(from.about(inFeaturesWorkerPageAbout)),
        computer = from.computer(inFeaturesWorkerPageComputer)?.let { all.views.computerName(it) },
        controls = all.worker.inWorkerView(from.controls(inFeaturesWorkerPageControls)),
    )

    fun inFeaturesOpenWorker(from: FlatInFeaturesOpenWorker): OpenWorkerOfFeatures = OpenWorkerOfFeatures(
        fonso = FonsoId(from.fonso()),
        work = all.details.inDetailsWorkKey(from.work(inFeaturesOpenWorkerWork)),
    )

    fun inFeaturesRestorePage(from: FlatInFeaturesRestorePage, last: RestorePageOfFeatures? = null): RestorePageOfFeatures = RestorePageOfFeatures(
        computer = ComputerKey(from.computer()),
        card = if (from.cardSame()) before(last).card else from.card(inFeaturesRestorePageCard)?.let { all.restore.inRestoreCard(it) },
        notice = if (from.hasNotice()) all.restore.inRestoreNotice(from.notice()) else null,
        trouble = if (from.troubleSame()) before(last).trouble else from.trouble(inFeaturesRestorePageTrouble)?.let { all.causes.inCausesTrouble(it) },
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
        FlatInFeaturesOpenHiringVariant.Places -> OpenHiringOfFeatures.Places(fonso = from.fonso()?.let { FonsoId(it) })
        FlatInFeaturesOpenHiringVariant.ChangeFirst -> OpenHiringOfFeatures.ChangeFirst(
            computer = ComputerKey(from.computer()),
            question = QuestionId(from.question()),
        )
        FlatInFeaturesOpenHiringVariant.Hire -> OpenHiringOfFeatures.Hire(key = from.key())
        FlatInFeaturesOpenHiringVariant.Again -> OpenHiringOfFeatures.Again(
            computer = ComputerKey(from.computer()),
            saved = SavedForm(bytes(from.savedAsByteBuffer())),
        )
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

    private fun pairOfComputerKeyAndComputerName(from: FlatPairOfComputerKeyAndComputerName) = Pair(ComputerKey(from.first()), all.views.computerName(from.second(pairOfComputerKeyAndComputerNameSecond)))

    private fun pairOfComputerKeyAndInApprovalNotHere(from: FlatPairOfComputerKeyAndInApprovalNotHere) = Pair(ComputerKey(from.first()), all.approval.inApprovalNotHere(from.second(pairOfComputerKeyAndInApprovalNotHereSecond)))

    private fun pairOfComputerKeyAndInInstallAsked(from: FlatPairOfComputerKeyAndInInstallAsked) = Pair(ComputerKey(from.first()), all.install.inInstallAsked(from.second(pairOfComputerKeyAndInInstallAskedSecond)))

    private fun pairOfComputerKeyAndInProgramsProgram(from: FlatPairOfComputerKeyAndInProgramsProgram) = Pair(ComputerKey(from.first()), all.programs.inProgramsProgram(from.second(pairOfComputerKeyAndInProgramsProgramSecond)))

    private fun pairOfFonsoIdAndFace(from: FlatPairOfFonsoIdAndFace) = Pair(FonsoId(from.first()), all.views.face(from.second(pairOfFonsoIdAndFaceSecond)))
}
