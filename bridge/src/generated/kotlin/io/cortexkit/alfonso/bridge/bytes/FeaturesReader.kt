// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ApprovalId
import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.SavedForm
import io.cortexkit.alfonso.bridge.connections.Seen as SeenOfConnections
import io.cortexkit.alfonso.bridge.features.AboutHistory as AboutHistoryOfFeatures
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
import io.cortexkit.alfonso.bridge.features.ContextView as ContextViewOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesAction as DevicesActionOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesBlocked as DevicesBlockedOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesButton as DevicesButtonOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesConfirmation as DevicesConfirmationOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesIcon as DevicesIconOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesLink as DevicesLinkOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesNotSent as DevicesNotSentOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesOffer as DevicesOfferOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesOutcome as DevicesOutcomeOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesPeer as DevicesPeerOfFeatures
import io.cortexkit.alfonso.bridge.features.DevicesRefusal as DevicesRefusalOfFeatures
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
import io.cortexkit.alfonso.bridge.features.MailPlace as MailPlaceOfFeatures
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
import io.cortexkit.alfonso.bridge.features.Picker as PickerOfFeatures
import io.cortexkit.alfonso.bridge.features.PickerPage as PickerPageOfFeatures
import io.cortexkit.alfonso.bridge.features.PickerRow as PickerRowOfFeatures
import io.cortexkit.alfonso.bridge.features.PickerSection as PickerSectionOfFeatures
import io.cortexkit.alfonso.bridge.features.Picks as PicksOfFeatures
import io.cortexkit.alfonso.bridge.features.PlaceRows as PlaceRowsOfFeatures
import io.cortexkit.alfonso.bridge.features.PlaceToMake as PlaceToMakeOfFeatures
import io.cortexkit.alfonso.bridge.features.PluginTopic as PluginTopicOfFeatures
import io.cortexkit.alfonso.bridge.features.PreviewState as PreviewStateOfFeatures
import io.cortexkit.alfonso.bridge.features.ProfilePage as ProfilePageOfFeatures
import io.cortexkit.alfonso.bridge.features.ProgramsPage as ProgramsPageOfFeatures
import io.cortexkit.alfonso.bridge.features.ProjectPage as ProjectPageOfFeatures
import io.cortexkit.alfonso.bridge.features.ProjectWords as ProjectWordsOfFeatures
import io.cortexkit.alfonso.bridge.features.ProposalNow as ProposalNowOfFeatures
import io.cortexkit.alfonso.bridge.features.QuotasComputer as QuotasComputerOfFeatures
import io.cortexkit.alfonso.bridge.features.QuotasPage as QuotasPageOfFeatures
import io.cortexkit.alfonso.bridge.features.ReachAt as ReachAtOfFeatures
import io.cortexkit.alfonso.bridge.features.ReachPage as ReachPageOfFeatures
import io.cortexkit.alfonso.bridge.features.ReadNow as ReadNowOfFeatures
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
import io.cortexkit.alfonso.bridge.features.ReviewAction as ReviewActionOfFeatures
import io.cortexkit.alfonso.bridge.features.ReviewButton as ReviewButtonOfFeatures
import io.cortexkit.alfonso.bridge.features.ReviewCard as ReviewCardOfFeatures
import io.cortexkit.alfonso.bridge.features.ReviewDetail as ReviewDetailOfFeatures
import io.cortexkit.alfonso.bridge.features.ReviewLink as ReviewLinkOfFeatures
import io.cortexkit.alfonso.bridge.features.ReviewNotice as ReviewNoticeOfFeatures
import io.cortexkit.alfonso.bridge.features.ReviewNoticeKind as ReviewNoticeKindOfFeatures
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
import io.cortexkit.alfonso.bridge.flat.CauseOn as FlatCauseOn
import io.cortexkit.alfonso.bridge.flat.ComputerName as FlatComputerName
import io.cortexkit.alfonso.bridge.flat.Face as FlatFace
import io.cortexkit.alfonso.bridge.flat.Fonso as FlatFonso
import io.cortexkit.alfonso.bridge.flat.InApprovalNotHere as FlatInApprovalNotHere
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsAskAgainWords as FlatInApprovalwordsAskAgainWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsVaultHoldWords as FlatInApprovalwordsVaultHoldWords
import io.cortexkit.alfonso.bridge.flat.InArtifactsPage as FlatInArtifactsPage
import io.cortexkit.alfonso.bridge.flat.InAutomationsAutomationKey as FlatInAutomationsAutomationKey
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
import io.cortexkit.alfonso.bridge.flat.InCausesLeads as FlatInCausesLeads
import io.cortexkit.alfonso.bridge.flat.InCausesTrouble as FlatInCausesTrouble
import io.cortexkit.alfonso.bridge.flat.InComputersPage as FlatInComputersPage
import io.cortexkit.alfonso.bridge.flat.InConnectionsConnectionKey as FlatInConnectionsConnectionKey
import io.cortexkit.alfonso.bridge.flat.InConnectionsConnectionPage as FlatInConnectionsConnectionPage
import io.cortexkit.alfonso.bridge.flat.InConnectionsDraftPage as FlatInConnectionsDraftPage
import io.cortexkit.alfonso.bridge.flat.InConnectionsHistoryPage as FlatInConnectionsHistoryPage
import io.cortexkit.alfonso.bridge.flat.InConnectionsLinkedService as FlatInConnectionsLinkedService
import io.cortexkit.alfonso.bridge.flat.InConnectionsListPage as FlatInConnectionsListPage
import io.cortexkit.alfonso.bridge.flat.InConnectionsOnlyHere as FlatInConnectionsOnlyHere
import io.cortexkit.alfonso.bridge.flat.InConnectionsRuleSharing as FlatInConnectionsRuleSharing
import io.cortexkit.alfonso.bridge.flat.InConnectionsRuleSheet as FlatInConnectionsRuleSheet
import io.cortexkit.alfonso.bridge.flat.InConnectionsToolsPage as FlatInConnectionsToolsPage
import io.cortexkit.alfonso.bridge.flat.InConnectionsUsePage as FlatInConnectionsUsePage
import io.cortexkit.alfonso.bridge.flat.InContextFacts as FlatInContextFacts
import io.cortexkit.alfonso.bridge.flat.InContextPanelFills as FlatInContextPanelFills
import io.cortexkit.alfonso.bridge.flat.InContextStepRow as FlatInContextStepRow
import io.cortexkit.alfonso.bridge.flat.InDetailsWorkKey as FlatInDetailsWorkKey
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
import io.cortexkit.alfonso.bridge.flat.InFoldersPage as FlatInFoldersPage
import io.cortexkit.alfonso.bridge.flat.InHiringEnded as FlatInHiringEnded
import io.cortexkit.alfonso.bridge.flat.InHiringFormPage as FlatInHiringFormPage
import io.cortexkit.alfonso.bridge.flat.InHiringHirePage as FlatInHiringHirePage
import io.cortexkit.alfonso.bridge.flat.InHiringInWorkspace as FlatInHiringInWorkspace
import io.cortexkit.alfonso.bridge.flat.InHiringPersonaPreview as FlatInHiringPersonaPreview
import io.cortexkit.alfonso.bridge.flat.InHistoryAnswer as FlatInHistoryAnswer
import io.cortexkit.alfonso.bridge.flat.InHistoryPage as FlatInHistoryPage
import io.cortexkit.alfonso.bridge.flat.InHistoryQuestion as FlatInHistoryQuestion
import io.cortexkit.alfonso.bridge.flat.InInstallAsked as FlatInInstallAsked
import io.cortexkit.alfonso.bridge.flat.InInstallPage as FlatInInstallPage
import io.cortexkit.alfonso.bridge.flat.InInstallText as FlatInInstallText
import io.cortexkit.alfonso.bridge.flat.InInstallUnderWay as FlatInInstallUnderWay
import io.cortexkit.alfonso.bridge.flat.InJourneyPage as FlatInJourneyPage
import io.cortexkit.alfonso.bridge.flat.InMailMailContent as FlatInMailMailContent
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
import io.cortexkit.alfonso.bridge.flat.InPackagewordsCatalogPackageSays as FlatInPackagewordsCatalogPackageSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsCatalogSays as FlatInPackagewordsCatalogSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsInstallSays as FlatInPackagewordsInstallSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsLine as FlatInPackagewordsLine
import io.cortexkit.alfonso.bridge.flat.InPackagewordsListSays as FlatInPackagewordsListSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsProjectSays as FlatInPackagewordsProjectSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsReviewSays as FlatInPackagewordsReviewSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsRowSays as FlatInPackagewordsRowSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsSheetSays as FlatInPackagewordsSheetSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsTextSays as FlatInPackagewordsTextSays
import io.cortexkit.alfonso.bridge.flat.InPackagewordsUnderWaySays as FlatInPackagewordsUnderWaySays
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
import io.cortexkit.alfonso.bridge.flat.InRunShown as FlatInRunShown
import io.cortexkit.alfonso.bridge.flat.InRunStands as FlatInRunStands
import io.cortexkit.alfonso.bridge.flat.InSecretsPage as FlatInSecretsPage
import io.cortexkit.alfonso.bridge.flat.InSecretsSheet as FlatInSecretsSheet
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.InSetupMoveExplanation as FlatInSetupMoveExplanation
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
import io.cortexkit.alfonso.bridge.flat.PairOfFonsoIdAndInSentencesSentence as FlatPairOfFonsoIdAndInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.PairOfInHistoryWhoseAndInSentencesSentence as FlatPairOfInHistoryWhoseAndInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.PersonaInfo as FlatPersonaInfo
import io.cortexkit.alfonso.bridge.flat.Reach as FlatReach
import io.cortexkit.alfonso.bridge.folders.RowKey as RowKeyOfFolders
import io.cortexkit.alfonso.bridge.programs.CardId as CardIdOfPrograms

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class FeaturesReader(private val all: DownReader) {
    private val inFeaturesAnswerBylineWordsSentence = FlatInSentencesSentence()
    private val inFeaturesAnswerFactLabel = FlatInSentencesSentence()
    private val inFeaturesAnswerFactValue = FlatInSentencesSentence()
    private val inFeaturesAnswerWordsAllowedHeading = FlatInSentencesSentence()
    private val inFeaturesAnswerWordsAnswer = FlatInSentencesSentence()
    private val inFeaturesAnswerWordsByline = FlatInFeaturesAnswerByline()
    private val inFeaturesAnswerWordsFrom = FlatInFeaturesAnswerFact()
    private val inFeaturesAnswerWordsHeading = FlatInSentencesSentence()
    private val inFeaturesAnswerWordsMoment = FlatInSentencesSentence()
    private val inFeaturesAnswerWordsNotes = FlatInSentencesSentence()
    private val inFeaturesAnswerWordsPage = FlatInSentencesSentence()
    private val inFeaturesAnswerWordsPermissions = FlatInSentencesSentence()
    private val inFeaturesAnswerWordsRefusedHeading = FlatInSentencesSentence()
    private val inFeaturesAnswerWordsTitle = FlatInSentencesSentence()
    private val inFeaturesAnswerWordsVerified = FlatInFeaturesAnswerFact()
    private val inFeaturesApprovalKeyCardWords = FlatInApprovalwordsAskAgainWords()
    private val inFeaturesAutomationRefusalKey = FlatInAutomationsAutomationKey()
    private val inFeaturesAutomationRefusalTrouble = FlatInCausesTrouble()
    private val inFeaturesAutomationsPageChangeExplanations = FlatInFeaturesAutomationRefusal()
    private val inFeaturesAutomationsPageDetailsExplanation = FlatInCausesTrouble()
    private val inFeaturesAutomationsPageFacts = FlatInAutomationsFacts()
    private val inFeaturesAutomationsPageFonsos = FlatFonso()
    private val inFeaturesAutomationsPageHeld = FlatInFeaturesHeldAutomation()
    private val inFeaturesAutomationsPageLines = FlatInAutomationsLine()
    private val inFeaturesAutomationsPageReviews = FlatInFeaturesReviewPage()
    private val inFeaturesAutomationsPageRowExplanations = FlatInFeaturesRowExplanation()
    private val inFeaturesAutomationsPageRunExplanations = FlatInFeaturesRunExplanation()
    private val inFeaturesAutomationsPageSheet = FlatInAutomationsSheet()
    private val inFeaturesAutomationsPageStandingExplanation = FlatInCausesTrouble()
    private val inFeaturesAutomationsPageView = FlatInAutomationsView()
    private val inFeaturesAutomationsPageWorkspaces = FlatInFeaturesInFilter()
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
    private val inFeaturesCatalogPageWords = FlatInFeaturesCatalogWords()
    private val inFeaturesCatalogWordsFilters = FlatInSentencesSentence()
    private val inFeaturesCatalogWordsInstall = FlatInPackagewordsInstallSays()
    private val inFeaturesCatalogWordsList = FlatInPackagewordsCatalogSays()
    private val inFeaturesCatalogWordsMissing = FlatInSentencesSentence()
    private val inFeaturesCatalogWordsPackageIt = FlatInPackagewordsCatalogPackageSays()
    private val inFeaturesCatalogWordsReview = FlatInPackagewordsReviewSays()
    private val inFeaturesCatalogWordsRows = FlatInFeaturesRowWords()
    private val inFeaturesCatalogWordsText = FlatInPackagewordsTextSays()
    private val inFeaturesCatalogWordsTopics = FlatInFeaturesPluginTopic()
    private val inFeaturesCatalogWordsUnderWay = FlatInPackagewordsUnderWaySays()
    private val inFeaturesComputerDevicesPageApprovalKey = FlatInFeaturesApprovalKeyCard()
    private val inFeaturesComputerDevicesPageConfirmation = FlatInFeaturesDevicesConfirmation()
    private val inFeaturesComputerDevicesPageOutcome = FlatInFeaturesDevicesOutcome()
    private val inFeaturesComputerDevicesPageSection = FlatInFeaturesDevicesSection()
    private val inFeaturesComputerDevicesPageStatus = FlatInFeaturesDevicesStatus()
    private val inFeaturesComputerOfPlacesName = FlatComputerName()
    private val inFeaturesComputerToPickName = FlatComputerName()
    private val inFeaturesConnectionsAtHistoryOpenConnection = FlatInFeaturesOpenConnection()
    private val inFeaturesConnectionsAtOneOpenConnection = FlatInFeaturesOpenConnection()
    private val inFeaturesConnectionsAtToolsOpenConnection = FlatInFeaturesOpenConnection()
    private val inFeaturesConnectionsPageAt = FlatInFeaturesConnectionsAt()
    private val inFeaturesConnectionsPageCannotSign = FlatInApprovalNotHere()
    private val inFeaturesConnectionsPageChangeExplanation = FlatInCausesTrouble()
    private val inFeaturesConnectionsPageDraft = FlatInConnectionsDraftPage()
    private val inFeaturesConnectionsPageDraftExplanation = FlatInCausesTrouble()
    private val inFeaturesConnectionsPageFaces = FlatInFeaturesFaceOf()
    private val inFeaturesConnectionsPageHistory = FlatInConnectionsHistoryPage()
    private val inFeaturesConnectionsPageList = FlatInConnectionsListPage()
    private val inFeaturesConnectionsPageOne = FlatInConnectionsConnectionPage()
    private val inFeaturesConnectionsPageOneUse = FlatInConnectionsUsePage()
    private val inFeaturesConnectionsPageOnlyHere = FlatInConnectionsOnlyHere()
    private val inFeaturesConnectionsPageProblemExplanation = FlatInCausesTrouble()
    private val inFeaturesConnectionsPageRuleSheet = FlatInConnectionsRuleSheet()
    private val inFeaturesConnectionsPageSharing = FlatInConnectionsRuleSharing()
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
    private val inFeaturesContextTabSummaryTrouble = FlatInCausesTrouble()
    private val inFeaturesDevicesActionIntroduceLeft = FlatInFeaturesDevicesPeer()
    private val inFeaturesDevicesActionIntroduceRight = FlatInFeaturesDevicesPeer()
    private val inFeaturesDevicesActionUnpairTarget = FlatInFeaturesDevicesPeer()
    private val inFeaturesDevicesButtonLabel = FlatInSentencesSentence()
    private val inFeaturesDevicesConfirmationComputer = FlatInFeaturesDevicesPeer()
    private val inFeaturesDevicesConfirmationNo = FlatInSentencesSentence()
    private val inFeaturesDevicesConfirmationTarget = FlatInFeaturesDevicesPeer()
    private val inFeaturesDevicesConfirmationTexts = FlatInSentencesSentence()
    private val inFeaturesDevicesConfirmationTitle = FlatInSentencesSentence()
    private val inFeaturesDevicesConfirmationYes = FlatInSentencesSentence()
    private val inFeaturesDevicesLinkBlocked = FlatInFeaturesDevicesBlocked()
    private val inFeaturesDevicesLinkButton = FlatInFeaturesDevicesButton()
    private val inFeaturesDevicesLinkText = FlatInSentencesSentence()
    private val inFeaturesDevicesLinkWhy = FlatInSentencesSentence()
    private val inFeaturesDevicesOutcomeAction = FlatInFeaturesDevicesAction()
    private val inFeaturesDevicesOutcomeComputer = FlatInFeaturesDevicesPeer()
    private val inFeaturesDevicesOutcomeResult = FlatInFeaturesDevicesResult()
    private val inFeaturesDevicesOutcomeText = FlatInSentencesSentence()
    private val inFeaturesDevicesRenameAsk = FlatInSentencesSentence()
    private val inFeaturesDevicesRenameBlocked = FlatInFeaturesDevicesBlocked()
    private val inFeaturesDevicesRenameButton = FlatInFeaturesDevicesButton()
    private val inFeaturesDevicesRenameCancel = FlatInSentencesSentence()
    private val inFeaturesDevicesRenameLabel = FlatInSentencesSentence()
    private val inFeaturesDevicesRenameMain = FlatInSentencesSentence()
    private val inFeaturesDevicesRenameNoName = FlatInSentencesSentence()
    private val inFeaturesDevicesRenameSave = FlatInSentencesSentence()
    private val inFeaturesDevicesRenameText = FlatInSentencesSentence()
    private val inFeaturesDevicesRenameWhy = FlatInSentencesSentence()
    private val inFeaturesDevicesRowBlocked = FlatInFeaturesDevicesBlocked()
    private val inFeaturesDevicesRowButton = FlatInFeaturesDevicesButton()
    private val inFeaturesDevicesRowDetails = FlatInSentencesSentence()
    private val inFeaturesDevicesRowName = FlatInSentencesSentence()
    private val inFeaturesDevicesRowWhy = FlatInSentencesSentence()
    private val inFeaturesDevicesSectionLines = FlatInSentencesSentence()
    private val inFeaturesDevicesSectionLinks = FlatInFeaturesDevicesLink()
    private val inFeaturesDevicesSectionRename = FlatInFeaturesDevicesRename()
    private val inFeaturesDevicesSectionRows = FlatInFeaturesDevicesRow()
    private val inFeaturesDevicesSectionTitle = FlatInSentencesSentence()
    private val inFeaturesDevicesStatusWaitingDevicesBlocked = FlatInFeaturesDevicesBlocked()
    private val inFeaturesFaceOfFace = FlatFace()
    private val inFeaturesFilePageOpening = FlatInRecoveryOpeningPage()
    private val inFeaturesFilePageUnfinished = FlatInFeaturesUnfinishedFile()
    private val inFeaturesFolderRowTroubleTrouble = FlatInCausesTrouble()
    private val inFeaturesFolderRowWordsState = FlatInSentencesSentence()
    private val inFeaturesFolderRowWordsWhy = FlatInSentencesSentence()
    private val inFeaturesFolderSheetWordsApprove = FlatInSentencesSentence()
    private val inFeaturesFolderSheetWordsStatus = FlatInSentencesSentence()
    private val inFeaturesFolderSheetWordsTitle = FlatInSentencesSentence()
    private val inFeaturesFolderSheetWordsWarning = FlatInSentencesSentence()
    private val inFeaturesFolderTappedTroubleTrouble = FlatInCausesTrouble()
    private val inFeaturesFoldersPageIts = FlatInFoldersPage()
    private val inFeaturesFoldersPageOn = FlatComputerName()
    private val inFeaturesFoldersPageRowTroubles = FlatInFeaturesFolderRowTrouble()
    private val inFeaturesFoldersPageTappedTroubles = FlatInFeaturesFolderTappedTrouble()
    private val inFeaturesFoldersPageTrouble = FlatInCausesTrouble()
    private val inFeaturesFoldersPageWords = FlatInFeaturesFoldersWords()
    private val inFeaturesFoldersWordsNotes = FlatInSentencesSentence()
    private val inFeaturesFoldersWordsProjects = FlatInSentencesSentence()
    private val inFeaturesFoldersWordsRetry = FlatInSentencesSentence()
    private val inFeaturesFoldersWordsRows = FlatInFeaturesFolderRowWords()
    private val inFeaturesFoldersWordsSheet = FlatInFeaturesFolderSheetWords()
    private val inFeaturesFoldersWordsTapped = FlatInSentencesSentence()
    private val inFeaturesFoldersWordsTitle = FlatInSentencesSentence()
    private val inFeaturesFoldersWordsWarning = FlatInSentencesSentence()
    private val inFeaturesFoldersWordsWorkspaces = FlatInSentencesSentence()
    private val inFeaturesHeldAutomationCauses = FlatInCausesTrouble()
    private val inFeaturesHeldAutomationKey = FlatInAutomationsAutomationKey()
    private val inFeaturesHeldAutomationLabel = FlatInSentencesSentence()
    private val inFeaturesHireOfOn = FlatComputerName()
    private val inFeaturesHireOfPage = FlatInHiringHirePage()
    private val inFeaturesHiringAtFormCreature = FlatFace()
    private val inFeaturesHiringAtFormForm = FlatInHiringFormPage()
    private val inFeaturesHiringAtFormLooks = FlatInFeaturesLooksPage()
    private val inFeaturesHiringAtFormModelsTrouble = FlatInCausesTrouble()
    private val inFeaturesHiringAtFormPicker = FlatInFeaturesPickerPage()
    private val inFeaturesHiringAtFormPlace = FlatInFeaturesPlaceRows()
    private val inFeaturesHiringAtProposalProposal = FlatInFeaturesProposalNow()
    private val inFeaturesHiringPageAt = FlatInFeaturesHiringAt()
    private val inFeaturesHiringPageFaces = FlatInFeaturesFaceOf()
    private val inFeaturesHiringPageHires = FlatInFeaturesHireOf()
    private val inFeaturesHiringPageRefused = FlatInCausesTrouble()
    private val inFeaturesHistoryLinesText = FlatInSentencesSentence()
    private val inFeaturesHistoryLinesTitle = FlatInSentencesSentence()
    private val inFeaturesHistoryPageAnswer = FlatInFeaturesOpenAnswer()
    private val inFeaturesHistoryPageFaces = FlatInFeaturesFaceOf()
    private val inFeaturesHistoryPageIts = FlatInHistoryPage()
    private val inFeaturesHistoryPageQuestion = FlatInHistoryQuestion()
    private val inFeaturesHistoryPageTroubles = FlatInFeaturesHistoryTrouble()
    private val inFeaturesHistoryPageWords = FlatInFeaturesHistoryWords()
    private val inFeaturesHistoryQuestionWordsButton = FlatInSentencesSentence()
    private val inFeaturesHistoryQuestionWordsParagraphs = FlatInSentencesSentence()
    private val inFeaturesHistoryQuestionWordsTitle = FlatInSentencesSentence()
    private val inFeaturesHistoryRowWordsAnswer = FlatInSentencesSentence()
    private val inFeaturesHistoryRowWordsAsker = FlatInFeaturesAnswerByline()
    private val inFeaturesHistoryRowWordsBy = FlatInSentencesSentence()
    private val inFeaturesHistoryRowWordsTitle = FlatInSentencesSentence()
    private val inFeaturesHistoryTroubleTrouble = FlatInCausesTrouble()
    private val inFeaturesHistoryWordsAllFonsos = FlatInSentencesSentence()
    private val inFeaturesHistoryWordsAnsweredBy = FlatInSentencesSentence()
    private val inFeaturesHistoryWordsBy = FlatPairOfInHistoryWhoseAndInSentencesSentence()
    private val inFeaturesHistoryWordsDelete = FlatInSentencesSentence()
    private val inFeaturesHistoryWordsDeletions = FlatInFeaturesHistoryLines()
    private val inFeaturesHistoryWordsEmpty = FlatInSentencesSentence()
    private val inFeaturesHistoryWordsFonso = FlatInSentencesSentence()
    private val inFeaturesHistoryWordsFonsos = FlatInSentencesSentence()
    private val inFeaturesHistoryWordsNotes = FlatInFeaturesHistoryLines()
    private val inFeaturesHistoryWordsOlder = FlatInSentencesSentence()
    private val inFeaturesHistoryWordsPull = FlatInSentencesSentence()
    private val inFeaturesHistoryWordsQuestion = FlatInFeaturesHistoryQuestionWords()
    private val inFeaturesHistoryWordsRows = FlatInFeaturesHistoryRowWords()
    private val inFeaturesHistoryWordsShowAll = FlatInSentencesSentence()
    private val inFeaturesHistoryWordsTitle = FlatInSentencesSentence()
    private val inFeaturesJourneyPageIts = FlatInJourneyPage()
    private val inFeaturesJourneyPageStoppedExplanation = FlatInCausesTrouble()
    private val inFeaturesLastWordComputer = FlatComputerName()
    private val inFeaturesLinesLines = FlatInShellsStepLines()
    private val inFeaturesLinesPart = FlatInFeaturesPart()
    private val inFeaturesLinkedServicesRows = FlatInConnectionsLinkedService()
    private val inFeaturesLookRowCreature = FlatFace()
    private val inFeaturesLooksPageCreature = FlatFace()
    private val inFeaturesLooksPageKinds = FlatInFeaturesLookRow()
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
    private val inFeaturesMakingNowExplanation = FlatInCausesTrouble()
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
    private val inFeaturesOpenAnswerWords = FlatInFeaturesAnswerWords()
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
    private val inFeaturesOpenToolPage = FlatInMakeupToolPage()
    private val inFeaturesOpenVerifyOpenVerify = FlatInFeaturesOpenVerify()
    private val inFeaturesOpenWorkerOpenWorker = FlatInFeaturesOpenWorker()
    private val inFeaturesOpenWorkerWork = FlatInDetailsWorkKey()
    private val inFeaturesPackagePageApprovals = FlatPairOfComputerKeyAndInInstallAsked()
    private val inFeaturesPackagePageId = FlatInCatalogPackageId()
    private val inFeaturesPackagePageIts = FlatInCatalogPackage()
    private val inFeaturesPackagePageReview = FlatInInstallAsked()
    private val inFeaturesPackagePageUnderWay = FlatInInstallUnderWay()
    private val inFeaturesPageAllComputersAllComputersPage = FlatInComputersPage()
    private val inFeaturesPageArtifactsPage = FlatInArtifactsPage()
    private val inFeaturesPageAutomationsAutomationsPage = FlatInFeaturesAutomationsPage()
    private val inFeaturesPageBudgetsBudgetsPage = FlatInFeaturesBudgetsPage()
    private val inFeaturesPageCatalogCatalogPage = FlatInFeaturesCatalogPage()
    private val inFeaturesPageComputerDevicesComputerDevicesPage = FlatInFeaturesComputerDevicesPage()
    private val inFeaturesPageConnectionsConnectionsPage = FlatInFeaturesConnectionsPage()
    private val inFeaturesPageContextContextPage = FlatInFeaturesContextPage()
    private val inFeaturesPageFoldersFoldersPage = FlatInFeaturesFoldersPage()
    private val inFeaturesPageHiringHiringPage = FlatInFeaturesHiringPage()
    private val inFeaturesPageHistoryHistoryPage = FlatInFeaturesHistoryPage()
    private val inFeaturesPageJourneyJourneyPage = FlatInFeaturesJourneyPage()
    private val inFeaturesPageMailMailPage = FlatInMailMailContent()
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
    private val inFeaturesPickerPageComputers = FlatInFeaturesComputerOfPlaces()
    private val inFeaturesPickerPageHint = FlatInSentencesSentence()
    private val inFeaturesPickerPageLine = FlatInSentencesSentence()
    private val inFeaturesPickerPageSections = FlatInFeaturesPickerSection()
    private val inFeaturesPickerRowDetail = FlatInSentencesSentence()
    private val inFeaturesPickerRowPicks = FlatInFeaturesPicks()
    private val inFeaturesPickerRowTitle = FlatInSentencesSentence()
    private val inFeaturesPickerSectionRows = FlatInFeaturesPickerRow()
    private val inFeaturesPickerSectionTitle = FlatInSentencesSentence()
    private val inFeaturesPicksMakeValue = FlatInFeaturesPlaceToMake()
    private val inFeaturesPlaceRowsComputers = FlatInFeaturesComputerToPick()
    private val inFeaturesPlaceRowsNewProject = FlatInSentencesSentence()
    private val inFeaturesPlaceRowsNewWorkspace = FlatInSentencesSentence()
    private val inFeaturesPlaceRowsProjectNote = FlatInSentencesSentence()
    private val inFeaturesPlaceRowsRegister = FlatInFeaturesRegisterWords()
    private val inFeaturesPlaceRowsWorkspace = FlatInHiringInWorkspace()
    private val inFeaturesPluginTopicExamples = FlatInPackagewordsLine()
    private val inFeaturesPluginTopicLabel = FlatInSentencesSentence()
    private val inFeaturesProfilePageIts = FlatInProfilePage()
    private val inFeaturesProfilePageKnown = FlatInProfileKnown()
    private val inFeaturesProgramsPageCards = FlatInFeaturesCardOfMessage()
    private val inFeaturesProgramsPageComputers = FlatPairOfComputerKeyAndComputerName()
    private val inFeaturesProgramsPageSheet = FlatInProgramsSheet()
    private val inFeaturesProgramsPageSignIns = FlatInFeaturesNeedsOfSignIn()
    private val inFeaturesProjectPageFonsos = FlatFonso()
    private val inFeaturesProjectPagePage = FlatInProjectPage()
    private val inFeaturesProjectPageWords = FlatInFeaturesProjectWords()
    private val inFeaturesProjectWordsKinds = FlatInPackagewordsListSays()
    private val inFeaturesProjectWordsPacks = FlatInPackagewordsListSays()
    private val inFeaturesProjectWordsPage = FlatInPackagewordsProjectSays()
    private val inFeaturesProjectWordsRoles = FlatPairOfFonsoIdAndInSentencesSentence()
    private val inFeaturesProjectWordsSheet = FlatInPackagewordsSheetSays()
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
    private val inFeaturesRegisterWordsAtProjectSentence = FlatInSentencesSentence()
    private val inFeaturesRegisterWordsAtWorkspaceSentence = FlatInSentencesSentence()
    private val inFeaturesRegisterWordsMadeSentence = FlatInSentencesSentence()
    private val inFeaturesRegisterWordsMakingSentence = FlatInSentencesSentence()
    private val inFeaturesRegisterWordsNotVerifiedSentence = FlatInSentencesSentence()
    private val inFeaturesRegisterWordsRefusedTrouble = FlatInCausesTrouble()
    private val inFeaturesRegisterWordsTryAgainSentence = FlatInSentencesSentence()
    private val inFeaturesRestoreCauseAdvice = FlatInSentencesSentence()
    private val inFeaturesRestoreCauseStep = FlatInCausesLeads()
    private val inFeaturesRestoreCauseText = FlatInSentencesSentence()
    private val inFeaturesRestoreChecklistHeading = FlatInSentencesSentence()
    private val inFeaturesRestoreChecklistRows = FlatInFeaturesRestoreTask()
    private val inFeaturesRestoreNoticeCauses = FlatInFeaturesRestoreCause()
    private val inFeaturesRestoreNoticeText = FlatInSentencesSentence()
    private val inFeaturesRestorePageChecklist = FlatInFeaturesRestoreChecklist()
    private val inFeaturesRestorePageNotice = FlatInFeaturesRestoreNotice()
    private val inFeaturesRestorePageRun = FlatInFeaturesRestoreRun()
    private val inFeaturesRestorePartCauses = FlatInFeaturesRestoreCause()
    private val inFeaturesRestorePartName = FlatInSentencesSentence()
    private val inFeaturesRestorePartProgress = FlatInFeaturesRestoreProgress()
    private val inFeaturesRestorePartState = FlatInSentencesSentence()
    private val inFeaturesRestoreProgressText = FlatInSentencesSentence()
    private val inFeaturesRestoreRunCauses = FlatInFeaturesRestoreCause()
    private val inFeaturesRestoreRunChats = FlatInSentencesSentence()
    private val inFeaturesRestoreRunContinuation = FlatInSentencesSentence()
    private val inFeaturesRestoreRunHeading = FlatInSentencesSentence()
    private val inFeaturesRestoreRunLostRemoved = FlatInSentencesSentence()
    private val inFeaturesRestoreRunParts = FlatInFeaturesRestorePart()
    private val inFeaturesRestoreRunPhase = FlatInSentencesSentence()
    private val inFeaturesRestoreRunProgress = FlatInFeaturesRestoreProgress()
    private val inFeaturesRestoreRunUnchanged = FlatInSentencesSentence()
    private val inFeaturesRestoreTaskCauses = FlatInFeaturesRestoreCause()
    private val inFeaturesReviewButtonLabel = FlatInSentencesSentence()
    private val inFeaturesReviewCardAdvice = FlatInSentencesSentence()
    private val inFeaturesReviewCardButtons = FlatInFeaturesReviewButton()
    private val inFeaturesReviewCardCanGoOn = FlatInFeaturesReviewLink()
    private val inFeaturesReviewCardDetail = FlatInFeaturesReviewDetail()
    private val inFeaturesReviewCardHeading = FlatInSentencesSentence()
    private val inFeaturesReviewCardIntro = FlatInSentencesSentence()
    private val inFeaturesReviewCardReminders = FlatInFeaturesReviewLink()
    private val inFeaturesReviewDetailCanGoOnIncomplete = FlatInSentencesSentence()
    private val inFeaturesReviewDetailCanGoOnIntro = FlatInSentencesSentence()
    private val inFeaturesReviewDetailCanGoOnRows = FlatInAutomationsCard()
    private val inFeaturesReviewDetailCanGoOnTitle = FlatInSentencesSentence()
    private val inFeaturesReviewDetailRemindersIncomplete = FlatInSentencesSentence()
    private val inFeaturesReviewDetailRemindersIntro = FlatInSentencesSentence()
    private val inFeaturesReviewDetailRemindersRemindersRows = FlatInFeaturesReviewReminder()
    private val inFeaturesReviewDetailRemindersTitle = FlatInSentencesSentence()
    private val inFeaturesReviewLinkLabel = FlatInSentencesSentence()
    private val inFeaturesReviewNoticeCauses = FlatInCausesTrouble()
    private val inFeaturesReviewNoticeCheckAgain = FlatInSentencesSentence()
    private val inFeaturesReviewNoticeText = FlatInSentencesSentence()
    private val inFeaturesReviewPageCard = FlatInFeaturesReviewCard()
    private val inFeaturesReviewPageNotice = FlatInFeaturesReviewNotice()
    private val inFeaturesReviewReminderHeading = FlatInSentencesSentence()
    private val inFeaturesReviewReminderOutcome = FlatInSentencesSentence()
    private val inFeaturesReviewReminderText = FlatInSentencesSentence()
    private val inFeaturesRowExplanationKey = FlatInAutomationsAutomationKey()
    private val inFeaturesRowExplanationTrouble = FlatInCausesTrouble()
    private val inFeaturesRowWordsInUse = FlatInPackagewordsRowSays()
    private val inFeaturesRowWordsRow = FlatInPackagewordsRowSays()
    private val inFeaturesRunExplanationTrouble = FlatInCausesTrouble()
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
    private val inFeaturesSecretsPageVaultHolds = FlatInFeaturesVaultHold()
    private val inFeaturesSetupPageFace = FlatFace()
    private val inFeaturesSetupPageFaces = FlatInFeaturesFaceOf()
    private val inFeaturesSetupPageIts = FlatInSetupPage()
    private val inFeaturesSetupPageModels = FlatInFeaturesNameOfModel()
    private val inFeaturesSetupPageModelsTrouble = FlatInCausesTrouble()
    private val inFeaturesSetupPageOn = FlatComputerName()
    private val inFeaturesSetupPageRefused = FlatInFeaturesSetupRefused()
    private val inFeaturesSetupPageStoppedExplanation = FlatInSetupMoveExplanation()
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
    private val inFeaturesSignInsPageVaultHolds = FlatInFeaturesVaultHold()
    private val inFeaturesStartedByFace = FlatFace()
    private val inFeaturesStepsPieceSteps = FlatInContextStepRow()
    private val inFeaturesTakenWhat = FlatInFeaturesWhole()
    private val inFeaturesThreadsPageOpen = FlatInFeaturesOpenThread()
    private val inFeaturesThreadsPageOtherFace = FlatFace()
    private val inFeaturesThreadsPageThread = FlatInThreadsThreadPage()
    private val inFeaturesUnfinishedFileName = FlatComputerName()
    private val inFeaturesVaultHoldWords = FlatInApprovalwordsVaultHoldWords()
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
    private val pairOfFonsoIdAndInSentencesSentenceSecond = FlatInSentencesSentence()
    private val pairOfInHistoryWhoseAndInSentencesSentenceSecond = FlatInSentencesSentence()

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
        FlatInFeaturesPageVariant.ComputerDevices -> PageOfFeatures.ComputerDevices(
            computerDevicesPage = inFeaturesComputerDevicesPage(from.computerDevicesPage(inFeaturesPageComputerDevicesComputerDevicesPage), (last as? PageOfFeatures.ComputerDevices)?.computerDevicesPage),
        )
        FlatInFeaturesPageVariant.Mail -> PageOfFeatures.Mail(
            mailPage = all.mail.inMailMailContent(from.mailPage(inFeaturesPageMailMailPage), (last as? PageOfFeatures.Mail)?.mailPage),
        )
        FlatInFeaturesPageVariant.AllComputers -> PageOfFeatures.AllComputers(
            page = all.computers.inComputersPage(from.allComputersPage(inFeaturesPageAllComputersAllComputersPage)),
        )
        else -> throw BadBytes("PageOfFeatures $variant")
    }

    fun inFeaturesProgramsPage(from: FlatInFeaturesProgramsPage, last: ProgramsPageOfFeatures? = null): ProgramsPageOfFeatures = ProgramsPageOfFeatures(
        cards = if (from.cardsSame()) before(last).cards else list(from.cardsLength()) { inFeaturesCardOfMessage(from.cards(inFeaturesProgramsPageCards, it)) },
        signIns = if (from.signInsSame()) before(last).signIns else list(from.signInsLength()) { inFeaturesNeedsOfSignIn(from.signIns(inFeaturesProgramsPageSignIns, it)) },
        sheet = if (from.sheetSame()) before(last).sheet else from.sheet(inFeaturesProgramsPageSheet)?.let { all.programs.inProgramsSheet(it) },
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
        vaultHolds = if (from.vaultHoldsSame()) before(last).vaultHolds else list(from.vaultHoldsLength()) { inFeaturesVaultHold(from.vaultHolds(inFeaturesSignInsPageVaultHolds, it)) },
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

    fun inFeaturesVaultHold(from: FlatInFeaturesVaultHold): VaultHoldOfFeatures = VaultHoldOfFeatures(
        computer = ComputerKey(from.computer()),
        words = all.approvalwords.inApprovalwordsVaultHoldWords(from.words(inFeaturesVaultHoldWords)),
    )

    fun inFeaturesLinkedServices(from: FlatInFeaturesLinkedServices): LinkedServicesOfFeatures = LinkedServicesOfFeatures(
        rows = list(from.rowsLength()) { all.connections.inConnectionsLinkedService(from.rows(inFeaturesLinkedServicesRows, it)) },
        status = all.connections.inConnectionsLinkedStatus(from.status()),
    )

    fun inFeaturesSecretsPage(from: FlatInFeaturesSecretsPage, last: SecretsPageOfFeatures? = null): SecretsPageOfFeatures = SecretsPageOfFeatures(
        list = if (from.listSame()) before(last).list else from.list(inFeaturesSecretsPageList)?.let { all.secrets.inSecretsPage(it) },
        vaultHolds = if (from.vaultHoldsSame()) before(last).vaultHolds else list(from.vaultHoldsLength()) { inFeaturesVaultHold(from.vaultHolds(inFeaturesSecretsPageVaultHolds, it)) },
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
        words = if (from.wordsSame()) before(last).words else inFeaturesFoldersWords(from.words(inFeaturesFoldersPageWords)),
        trouble = from.trouble(inFeaturesFoldersPageTrouble)?.let { all.causes.inCausesTrouble(it) },
        rowTroubles = if (from.rowTroublesSame()) before(last).rowTroubles else list(from.rowTroublesLength()) { inFeaturesFolderRowTrouble(from.rowTroubles(inFeaturesFoldersPageRowTroubles, it)) },
        tappedTroubles = if (from.tappedTroublesSame()) before(last).tappedTroubles else list(from.tappedTroublesLength()) { inFeaturesFolderTappedTrouble(from.tappedTroubles(inFeaturesFoldersPageTappedTroubles, it)) },
    )

    fun inFeaturesFoldersWords(from: FlatInFeaturesFoldersWords): FoldersWordsOfFeatures = FoldersWordsOfFeatures(
        title = all.sentences.inSentencesSentence(from.title(inFeaturesFoldersWordsTitle)),
        warning = all.sentences.inSentencesSentence(from.warning(inFeaturesFoldersWordsWarning)),
        workspaces = all.sentences.inSentencesSentence(from.workspaces(inFeaturesFoldersWordsWorkspaces)),
        projects = all.sentences.inSentencesSentence(from.projects(inFeaturesFoldersWordsProjects)),
        notes = list(from.notesLength()) { all.sentences.inSentencesSentence(from.notes(inFeaturesFoldersWordsNotes, it)) },
        retry = from.retry(inFeaturesFoldersWordsRetry)?.let { all.sentences.inSentencesSentence(it) },
        rows = list(from.rowsLength()) { inFeaturesFolderRowWords(from.rows(inFeaturesFoldersWordsRows, it)) },
        tapped = list(from.tappedLength()) { all.sentences.inSentencesSentence(from.tapped(inFeaturesFoldersWordsTapped, it)) },
        sheet = from.sheet(inFeaturesFoldersWordsSheet)?.let { inFeaturesFolderSheetWords(it) },
    )

    fun inFeaturesFolderRowWords(from: FlatInFeaturesFolderRowWords): FolderRowWordsOfFeatures = FolderRowWordsOfFeatures(
        row = RowKeyOfFolders(from.row()),
        state = from.state(inFeaturesFolderRowWordsState)?.let { all.sentences.inSentencesSentence(it) },
        why = from.why(inFeaturesFolderRowWordsWhy)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inFeaturesFolderSheetWords(from: FlatInFeaturesFolderSheetWords): FolderSheetWordsOfFeatures = FolderSheetWordsOfFeatures(
        title = all.sentences.inSentencesSentence(from.title(inFeaturesFolderSheetWordsTitle)),
        warning = all.sentences.inSentencesSentence(from.warning(inFeaturesFolderSheetWordsWarning)),
        status = from.status(inFeaturesFolderSheetWordsStatus)?.let { all.sentences.inSentencesSentence(it) },
        approve = all.sentences.inSentencesSentence(from.approve(inFeaturesFolderSheetWordsApprove)),
    )

    fun inFeaturesFolderRowTrouble(from: FlatInFeaturesFolderRowTrouble): FolderRowTroubleOfFeatures = FolderRowTroubleOfFeatures(
        row = RowKeyOfFolders(from.row()),
        trouble = all.causes.inCausesTrouble(from.trouble(inFeaturesFolderRowTroubleTrouble)),
    )

    fun inFeaturesFolderTappedTrouble(from: FlatInFeaturesFolderTappedTrouble): FolderTappedTroubleOfFeatures = FolderTappedTroubleOfFeatures(
        at = from.at(),
        trouble = all.causes.inCausesTrouble(from.trouble(inFeaturesFolderTappedTroubleTrouble)),
    )

    fun inFeaturesHistoryPage(from: FlatInFeaturesHistoryPage, last: HistoryPageOfFeatures? = null): HistoryPageOfFeatures = HistoryPageOfFeatures(
        its = if (from.itsSame()) before(last).its else all.history.inHistoryPage(from.its(inFeaturesHistoryPageIts), last?.its),
        words = if (from.wordsSame()) before(last).words else inFeaturesHistoryWords(from.words(inFeaturesHistoryPageWords)),
        answer = if (from.answerSame()) before(last).answer else from.answer(inFeaturesHistoryPageAnswer)?.let { inFeaturesOpenAnswer(it) },
        question = from.question(inFeaturesHistoryPageQuestion)?.let { all.history.inHistoryQuestion(it) },
        faces = if (from.facesSame()) before(last).faces else list(from.facesLength()) { inFeaturesFaceOf(from.faces(inFeaturesHistoryPageFaces, it)) },
        troubles = if (from.troublesSame()) before(last).troubles else list(from.troublesLength()) { inFeaturesHistoryTrouble(from.troubles(inFeaturesHistoryPageTroubles, it)) },
    )

    fun inFeaturesHistoryWords(from: FlatInFeaturesHistoryWords): HistoryWordsOfFeatures = HistoryWordsOfFeatures(
        title = all.sentences.inSentencesSentence(from.title(inFeaturesHistoryWordsTitle)),
        answeredBy = all.sentences.inSentencesSentence(from.answeredBy(inFeaturesHistoryWordsAnsweredBy)),
        by = list(from.byLength()) { pairOfInHistoryWhoseAndInSentencesSentence(from.by(inFeaturesHistoryWordsBy, it)) },
        fonso = all.sentences.inSentencesSentence(from.fonso(inFeaturesHistoryWordsFonso)),
        allFonsos = all.sentences.inSentencesSentence(from.allFonsos(inFeaturesHistoryWordsAllFonsos)),
        fonsos = list(from.fonsosLength()) { all.sentences.inSentencesSentence(from.fonsos(inFeaturesHistoryWordsFonsos, it)) },
        empty = from.empty(inFeaturesHistoryWordsEmpty)?.let { all.sentences.inSentencesSentence(it) },
        showAll = from.showAll(inFeaturesHistoryWordsShowAll)?.let { all.sentences.inSentencesSentence(it) },
        older = from.older(inFeaturesHistoryWordsOlder)?.let { all.sentences.inSentencesSentence(it) },
        notes = list(from.notesLength()) { inFeaturesHistoryLines(from.notes(inFeaturesHistoryWordsNotes, it)) },
        pull = from.pull(inFeaturesHistoryWordsPull)?.let { all.sentences.inSentencesSentence(it) },
        delete = list(from.deleteLength()) { all.sentences.inSentencesSentence(from.delete(inFeaturesHistoryWordsDelete, it)) },
        deletions = list(from.deletionsLength()) { inFeaturesHistoryLines(from.deletions(inFeaturesHistoryWordsDeletions, it)) },
        rows = list(from.rowsLength()) { inFeaturesHistoryRowWords(from.rows(inFeaturesHistoryWordsRows, it)) },
        question = from.question(inFeaturesHistoryWordsQuestion)?.let { inFeaturesHistoryQuestionWords(it) },
    )

    fun inFeaturesHistoryLines(from: FlatInFeaturesHistoryLines): HistoryLinesOfFeatures = HistoryLinesOfFeatures(
        title = all.sentences.inSentencesSentence(from.title(inFeaturesHistoryLinesTitle)),
        text = from.text(inFeaturesHistoryLinesText)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inFeaturesHistoryRowWords(from: FlatInFeaturesHistoryRowWords): HistoryRowWordsOfFeatures = HistoryRowWordsOfFeatures(
        title = from.title(inFeaturesHistoryRowWordsTitle)?.let { all.sentences.inSentencesSentence(it) },
        asker = list(from.askerLength()) { inFeaturesAnswerByline(from.asker(inFeaturesHistoryRowWordsAsker, it)) },
        answer = from.answer(inFeaturesHistoryRowWordsAnswer)?.let { all.sentences.inSentencesSentence(it) },
        by = all.sentences.inSentencesSentence(from.by(inFeaturesHistoryRowWordsBy)),
    )

    fun inFeaturesAnswerByline(from: FlatInFeaturesAnswerByline): AnswerBylineOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesAnswerBylineVariant.Words -> AnswerBylineOfFeatures.Words(
            sentence = all.sentences.inSentencesSentence(from.sentence(inFeaturesAnswerBylineWordsSentence)),
        )
        FlatInFeaturesAnswerBylineVariant.AsWritten -> AnswerBylineOfFeatures.AsWritten(text = from.text())
        else -> throw BadBytes("AnswerBylineOfFeatures $variant")
    }

    fun inFeaturesHistoryQuestionWords(from: FlatInFeaturesHistoryQuestionWords): HistoryQuestionWordsOfFeatures = HistoryQuestionWordsOfFeatures(
        title = all.sentences.inSentencesSentence(from.title(inFeaturesHistoryQuestionWordsTitle)),
        paragraphs = list(from.paragraphsLength()) { all.sentences.inSentencesSentence(from.paragraphs(inFeaturesHistoryQuestionWordsParagraphs, it)) },
        button = all.sentences.inSentencesSentence(from.button(inFeaturesHistoryQuestionWordsButton)),
    )

    fun inFeaturesOpenAnswer(from: FlatInFeaturesOpenAnswer): OpenAnswerOfFeatures = OpenAnswerOfFeatures(
        its = all.history.inHistoryAnswer(from.its(inFeaturesOpenAnswerIts)),
        face = from.face(inFeaturesOpenAnswerFace)?.let { all.views.face(it) },
        words = inFeaturesAnswerWords(from.words(inFeaturesOpenAnswerWords)),
    )

    fun inFeaturesAnswerWords(from: FlatInFeaturesAnswerWords): AnswerWordsOfFeatures = AnswerWordsOfFeatures(
        page = all.sentences.inSentencesSentence(from.page(inFeaturesAnswerWordsPage)),
        title = from.title(inFeaturesAnswerWordsTitle)?.let { all.sentences.inSentencesSentence(it) },
        byline = list(from.bylineLength()) { inFeaturesAnswerByline(from.byline(inFeaturesAnswerWordsByline, it)) },
        allowedHeading = from.allowedHeading(inFeaturesAnswerWordsAllowedHeading)?.let { all.sentences.inSentencesSentence(it) },
        refusedHeading = from.refusedHeading(inFeaturesAnswerWordsRefusedHeading)?.let { all.sentences.inSentencesSentence(it) },
        heading = all.sentences.inSentencesSentence(from.heading(inFeaturesAnswerWordsHeading)),
        answer = from.answer(inFeaturesAnswerWordsAnswer)?.let { all.sentences.inSentencesSentence(it) },
        moment = all.sentences.inSentencesSentence(from.moment(inFeaturesAnswerWordsMoment)),
        from = inFeaturesAnswerFact(from.from(inFeaturesAnswerWordsFrom)),
        verified = from.verified(inFeaturesAnswerWordsVerified)?.let { inFeaturesAnswerFact(it) },
        notes = list(from.notesLength()) { all.sentences.inSentencesSentence(from.notes(inFeaturesAnswerWordsNotes, it)) },
        permissions = list(from.permissionsLength()) { all.sentences.inSentencesSentence(from.permissions(inFeaturesAnswerWordsPermissions, it)) },
    )

    fun inFeaturesAnswerFact(from: FlatInFeaturesAnswerFact): AnswerFactOfFeatures = AnswerFactOfFeatures(
        label = all.sentences.inSentencesSentence(from.label(inFeaturesAnswerFactLabel)),
        value = all.sentences.inSentencesSentence(from.value(inFeaturesAnswerFactValue)),
    )

    fun inFeaturesFaceOf(from: FlatInFeaturesFaceOf): FaceOfOfFeatures = FaceOfOfFeatures(
        fonso = FonsoId(from.fonso()),
        face = all.views.face(from.face(inFeaturesFaceOfFace)),
    )

    fun inFeaturesHistoryTrouble(from: FlatInFeaturesHistoryTrouble): HistoryTroubleOfFeatures = HistoryTroubleOfFeatures(
        about = inFeaturesAboutHistory(from.about()),
        computer = ComputerKey(from.computer()),
        trouble = all.causes.inCausesTrouble(from.trouble(inFeaturesHistoryTroubleTrouble)),
    )

    fun inFeaturesAboutHistory(number: Int): AboutHistoryOfFeatures = AboutHistoryOfFeatures.entries[number]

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
        FlatInFeaturesHiringAtVariant.Proposal -> HiringAtOfFeatures.Proposal(
            proposal = inFeaturesProposalNow(from.proposal(inFeaturesHiringAtProposalProposal)),
        )
        FlatInFeaturesHiringAtVariant.Form -> HiringAtOfFeatures.Form(
            form = if (from.formSame()) before((last as? HiringAtOfFeatures.Form)).form else all.hiring.inHiringFormPage(from.form(inFeaturesHiringAtFormForm)),
            purposeForm = from.purposeForm(),
            place = inFeaturesPlaceRows(from.place(inFeaturesHiringAtFormPlace)),
            picker = if (from.pickerSame()) before((last as? HiringAtOfFeatures.Form)).picker else from.picker(inFeaturesHiringAtFormPicker)?.let { inFeaturesPickerPage(it) },
            creature = all.views.face(from.creature(inFeaturesHiringAtFormCreature)),
            looks = from.looks(inFeaturesHiringAtFormLooks)?.let { inFeaturesLooksPage(it) },
            models = inFeaturesReadNow(from.models()),
            modelsTrouble = from.modelsTrouble(inFeaturesHiringAtFormModelsTrouble)?.let { all.causes.inCausesTrouble(it) },
            computer = from.computer()?.let { ComputerKey(it) },
            saved = SavedForm(bytes(from.savedAsByteBuffer())),
        )
        else -> throw BadBytes("HiringAtOfFeatures $variant")
    }

    fun inFeaturesProposalNow(from: FlatInFeaturesProposalNow): ProposalNowOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesProposalNowVariant.Reading -> ProposalNowOfFeatures.Reading(now = inFeaturesReadNow(from.now()))
        FlatInFeaturesProposalNowVariant.Over -> ProposalNowOfFeatures.Over(
            ended = all.hiring.inHiringEnded(from.ended(inFeaturesProposalNowOverEnded)),
        )
        FlatInFeaturesProposalNowVariant.Cannot -> ProposalNowOfFeatures.Cannot(why = all.hiring.inHiringCannotHire(from.why()))
        FlatInFeaturesProposalNowVariant.NotAHire -> ProposalNowOfFeatures.NotAHire
        else -> throw BadBytes("ProposalNowOfFeatures $variant")
    }

    fun inFeaturesReadNow(number: Int): ReadNowOfFeatures = ReadNowOfFeatures.entries[number]

    fun inFeaturesPlaceRows(from: FlatInFeaturesPlaceRows): PlaceRowsOfFeatures = PlaceRowsOfFeatures(
        canChange = from.canChange(),
        workspace = from.workspace(inFeaturesPlaceRowsWorkspace)?.let { all.hiring.inHiringInWorkspace(it) },
        showsComputer = from.showsComputer(),
        computers = list(from.computersLength()) { inFeaturesComputerToPick(from.computers(inFeaturesPlaceRowsComputers, it)) },
        newProject = from.newProject(inFeaturesPlaceRowsNewProject)?.let { all.sentences.inSentencesSentence(it) },
        newWorkspace = from.newWorkspace(inFeaturesPlaceRowsNewWorkspace)?.let { all.sentences.inSentencesSentence(it) },
        register = from.register(inFeaturesPlaceRowsRegister)?.let { inFeaturesRegisterWords(it) },
        projectNote = from.projectNote(inFeaturesPlaceRowsProjectNote)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inFeaturesComputerToPick(from: FlatInFeaturesComputerToPick): ComputerToPickOfFeatures = ComputerToPickOfFeatures(
        key = ComputerKey(from.key()),
        name = all.views.computerName(from.name(inFeaturesComputerToPickName)),
        isChosen = from.isChosen(),
    )

    fun inFeaturesRegisterWords(from: FlatInFeaturesRegisterWords): RegisterWordsOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesRegisterWordsVariant.Making -> RegisterWordsOfFeatures.Making(
            sentence = all.sentences.inSentencesSentence(from.sentence(inFeaturesRegisterWordsMakingSentence)),
        )
        FlatInFeaturesRegisterWordsVariant.TryAgain -> RegisterWordsOfFeatures.TryAgain(
            sentence = all.sentences.inSentencesSentence(from.sentence(inFeaturesRegisterWordsTryAgainSentence)),
        )
        FlatInFeaturesRegisterWordsVariant.AtProject -> RegisterWordsOfFeatures.AtProject(
            sentence = all.sentences.inSentencesSentence(from.sentence(inFeaturesRegisterWordsAtProjectSentence)),
        )
        FlatInFeaturesRegisterWordsVariant.AtWorkspace -> RegisterWordsOfFeatures.AtWorkspace(
            sentence = all.sentences.inSentencesSentence(from.sentence(inFeaturesRegisterWordsAtWorkspaceSentence)),
        )
        FlatInFeaturesRegisterWordsVariant.NotVerified -> RegisterWordsOfFeatures.NotVerified(
            sentence = all.sentences.inSentencesSentence(from.sentence(inFeaturesRegisterWordsNotVerifiedSentence)),
        )
        FlatInFeaturesRegisterWordsVariant.NotSent -> RegisterWordsOfFeatures.NotSent
        FlatInFeaturesRegisterWordsVariant.Refused -> RegisterWordsOfFeatures.Refused(
            code = from.code(),
            trouble = from.trouble(inFeaturesRegisterWordsRefusedTrouble)?.let { all.causes.inCausesTrouble(it) },
        )
        FlatInFeaturesRegisterWordsVariant.Made -> RegisterWordsOfFeatures.Made(
            sentence = all.sentences.inSentencesSentence(from.sentence(inFeaturesRegisterWordsMadeSentence)),
        )
        else -> throw BadBytes("RegisterWordsOfFeatures $variant")
    }

    fun inFeaturesPickerPage(from: FlatInFeaturesPickerPage): PickerPageOfFeatures = PickerPageOfFeatures(
        picker = inFeaturesPicker(from.picker()),
        typed = from.typed(),
        hint = all.sentences.inSentencesSentence(from.hint(inFeaturesPickerPageHint)),
        line = from.line(inFeaturesPickerPageLine)?.let { all.sentences.inSentencesSentence(it) },
        sections = list(from.sectionsLength()) { inFeaturesPickerSection(from.sections(inFeaturesPickerPageSections, it)) },
        computers = list(from.computersLength()) { inFeaturesComputerOfPlaces(from.computers(inFeaturesPickerPageComputers, it)) },
    )

    fun inFeaturesPicker(number: Int): PickerOfFeatures = PickerOfFeatures.entries[number]

    fun inFeaturesPickerSection(from: FlatInFeaturesPickerSection): PickerSectionOfFeatures = PickerSectionOfFeatures(
        title = from.title(inFeaturesPickerSectionTitle)?.let { all.sentences.inSentencesSentence(it) },
        rows = list(from.rowsLength()) { inFeaturesPickerRow(from.rows(inFeaturesPickerSectionRows, it)) },
    )

    fun inFeaturesPickerRow(from: FlatInFeaturesPickerRow): PickerRowOfFeatures = PickerRowOfFeatures(
        title = all.sentences.inSentencesSentence(from.title(inFeaturesPickerRowTitle)),
        detail = from.detail(inFeaturesPickerRowDetail)?.let { all.sentences.inSentencesSentence(it) },
        showsDetail = from.showsDetail(),
        isChosen = from.isChosen(),
        picks = inFeaturesPicks(from.picks(inFeaturesPickerRowPicks)),
        head = from.head()?.let { FonsoId(it) },
    )

    fun inFeaturesPicks(from: FlatInFeaturesPicks): PicksOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesPicksVariant.Project -> PicksOfFeatures.Project(id = from.id())
        FlatInFeaturesPicksVariant.Workspace -> PicksOfFeatures.Workspace(id = from.workspaceId())
        FlatInFeaturesPicksVariant.WorkspaceHead -> PicksOfFeatures.WorkspaceHead(id = from.id())
        FlatInFeaturesPicksVariant.Name -> PicksOfFeatures.Name
        FlatInFeaturesPicksVariant.Make -> PicksOfFeatures.Make(value = inFeaturesPlaceToMake(from.value(inFeaturesPicksMakeValue)))
        else -> throw BadBytes("PicksOfFeatures $variant")
    }

    fun inFeaturesPlaceToMake(from: FlatInFeaturesPlaceToMake): PlaceToMakeOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesPlaceToMakeVariant.LikeTheFonso -> PlaceToMakeOfFeatures.LikeTheFonso
        FlatInFeaturesPlaceToMakeVariant.Project -> PlaceToMakeOfFeatures.Project(name = from.name())
        FlatInFeaturesPlaceToMakeVariant.Workspace -> PlaceToMakeOfFeatures.Workspace(name = from.name())
        else -> throw BadBytes("PlaceToMakeOfFeatures $variant")
    }

    fun inFeaturesComputerOfPlaces(from: FlatInFeaturesComputerOfPlaces): ComputerOfPlacesOfFeatures = ComputerOfPlacesOfFeatures(
        key = ComputerKey(from.key()),
        name = all.views.computerName(from.name(inFeaturesComputerOfPlacesName)),
        read = inFeaturesReadNow(from.read()),
        cannotHire = from.cannotHire(),
    )

    fun inFeaturesLooksPage(from: FlatInFeaturesLooksPage): LooksPageOfFeatures = LooksPageOfFeatures(
        creature = all.views.face(from.creature(inFeaturesLooksPageCreature)),
        kinds = list(from.kindsLength()) { inFeaturesLookRow(from.kinds(inFeaturesLooksPageKinds, it)) },
    )

    fun inFeaturesLookRow(from: FlatInFeaturesLookRow): LookRowOfFeatures = LookRowOfFeatures(
        kind = from.kind(),
        of = from.of(),
        creature = all.views.face(from.creature(inFeaturesLookRowCreature)),
        isChosen = from.isChosen(),
    )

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
        stoppedExplanation = from.stoppedExplanation(inFeaturesSetupPageStoppedExplanation)?.let { all.setup.inSetupMoveExplanation(it) },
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
        stoppedExplanation = if (from.stoppedExplanationSame()) before(last).stoppedExplanation else from.stoppedExplanation(inFeaturesJourneyPageStoppedExplanation)?.let { all.causes.inCausesTrouble(it) },
    )

    fun inFeaturesAutomationsPage(from: FlatInFeaturesAutomationsPage, last: AutomationsPageOfFeatures? = null): AutomationsPageOfFeatures = AutomationsPageOfFeatures(
        view = all.automations.inAutomationsView(from.view(inFeaturesAutomationsPageView)),
        lines = if (from.linesSame()) before(last).lines else list(from.linesLength()) { all.automations.inAutomationsLine(from.lines(inFeaturesAutomationsPageLines, it)) },
        facts = if (from.factsSame()) before(last).facts else all.automations.inAutomationsFacts(from.facts(inFeaturesAutomationsPageFacts), last?.facts),
        sheet = if (from.sheetSame()) before(last).sheet else from.sheet(inFeaturesAutomationsPageSheet)?.let { all.automations.inAutomationsSheet(it, last?.sheet) },
        standingExplanation = from.standingExplanation(inFeaturesAutomationsPageStandingExplanation)?.let { all.causes.inCausesTrouble(it) },
        detailsExplanation = from.detailsExplanation(inFeaturesAutomationsPageDetailsExplanation)?.let { all.causes.inCausesTrouble(it) },
        runExplanations = list(from.runExplanationsLength()) { inFeaturesRunExplanation(from.runExplanations(inFeaturesAutomationsPageRunExplanations, it)) },
        changeExplanations = list(from.changeExplanationsLength()) { inFeaturesAutomationRefusal(from.changeExplanations(inFeaturesAutomationsPageChangeExplanations, it)) },
        longestSearch = from.longestSearch(),
        fonsos = if (from.fonsosSame()) before(last).fonsos else list(from.fonsosLength()) { all.feature.fonso(from.fonsos(inFeaturesAutomationsPageFonsos, it)) },
        workspaces = if (from.workspacesSame()) before(last).workspaces else list(from.workspacesLength()) { inFeaturesInFilter(from.workspaces(inFeaturesAutomationsPageWorkspaces, it)) },
        reviews = if (from.reviewsSame()) before(last).reviews else list(from.reviewsLength()) { inFeaturesReviewPage(from.reviews(inFeaturesAutomationsPageReviews, it)) },
        held = if (from.heldSame()) before(last).held else list(from.heldLength()) { inFeaturesHeldAutomation(from.held(inFeaturesAutomationsPageHeld, it)) },
        rowExplanations = list(from.rowExplanationsLength()) { inFeaturesRowExplanation(from.rowExplanations(inFeaturesAutomationsPageRowExplanations, it)) },
    )

    fun inFeaturesRunExplanation(from: FlatInFeaturesRunExplanation): RunExplanationOfFeatures = RunExplanationOfFeatures(
        id = from.id(),
        trouble = all.causes.inCausesTrouble(from.trouble(inFeaturesRunExplanationTrouble)),
    )

    fun inFeaturesAutomationRefusal(from: FlatInFeaturesAutomationRefusal): AutomationRefusalOfFeatures = AutomationRefusalOfFeatures(
        key = all.automations.inAutomationsAutomationKey(from.key(inFeaturesAutomationRefusalKey)),
        trouble = all.causes.inCausesTrouble(from.trouble(inFeaturesAutomationRefusalTrouble)),
        approval = from.approval()?.let { ApprovalId(it) },
    )

    fun inFeaturesInFilter(from: FlatInFeaturesInFilter): InFilterOfFeatures = InFilterOfFeatures(
        id = from.id(),
        name = from.name(),
    )

    fun inFeaturesReviewPage(from: FlatInFeaturesReviewPage): ReviewPageOfFeatures = ReviewPageOfFeatures(
        computer = ComputerKey(from.computer()),
        seen = if (from.hasSeen()) from.seen() else null,
        notice = from.notice(inFeaturesReviewPageNotice)?.let { inFeaturesReviewNotice(it) },
        card = from.card(inFeaturesReviewPageCard)?.let { inFeaturesReviewCard(it) },
    )

    fun inFeaturesReviewNotice(from: FlatInFeaturesReviewNotice): ReviewNoticeOfFeatures = ReviewNoticeOfFeatures(
        kind = inFeaturesReviewNoticeKind(from.kind()),
        text = all.sentences.inSentencesSentence(from.text(inFeaturesReviewNoticeText)),
        causes = list(from.causesLength()) { all.causes.inCausesTrouble(from.causes(inFeaturesReviewNoticeCauses, it)) },
        checkAgain = from.checkAgain(inFeaturesReviewNoticeCheckAgain)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inFeaturesReviewNoticeKind(number: Int): ReviewNoticeKindOfFeatures = ReviewNoticeKindOfFeatures.entries[number]

    fun inFeaturesReviewCard(from: FlatInFeaturesReviewCard): ReviewCardOfFeatures = ReviewCardOfFeatures(
        heading = all.sentences.inSentencesSentence(from.heading(inFeaturesReviewCardHeading)),
        intro = from.intro(inFeaturesReviewCardIntro)?.let { all.sentences.inSentencesSentence(it) },
        canGoOn = inFeaturesReviewLink(from.canGoOn(inFeaturesReviewCardCanGoOn)),
        reminders = inFeaturesReviewLink(from.reminders(inFeaturesReviewCardReminders)),
        canOpen = from.canOpen(),
        buttons = list(from.buttonsLength()) { inFeaturesReviewButton(from.buttons(inFeaturesReviewCardButtons, it)) },
        canPress = from.canPress(),
        sending = if (from.hasSending()) inFeaturesReviewAction(from.sending()) else null,
        advice = from.advice(inFeaturesReviewCardAdvice)?.let { all.sentences.inSentencesSentence(it) },
        detail = from.detail(inFeaturesReviewCardDetail)?.let { inFeaturesReviewDetail(it) },
    )

    fun inFeaturesReviewLink(from: FlatInFeaturesReviewLink): ReviewLinkOfFeatures = ReviewLinkOfFeatures(
        label = all.sentences.inSentencesSentence(from.label(inFeaturesReviewLinkLabel)),
        count = from.count(),
    )

    fun inFeaturesReviewButton(from: FlatInFeaturesReviewButton): ReviewButtonOfFeatures = ReviewButtonOfFeatures(
        label = all.sentences.inSentencesSentence(from.label(inFeaturesReviewButtonLabel)),
        action = inFeaturesReviewAction(from.action()),
    )

    fun inFeaturesReviewAction(number: Int): ReviewActionOfFeatures = ReviewActionOfFeatures.entries[number]

    fun inFeaturesReviewDetail(from: FlatInFeaturesReviewDetail): ReviewDetailOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesReviewDetailVariant.CanGoOn -> ReviewDetailOfFeatures.CanGoOn(
            title = all.sentences.inSentencesSentence(from.title(inFeaturesReviewDetailCanGoOnTitle)),
            intro = all.sentences.inSentencesSentence(from.intro(inFeaturesReviewDetailCanGoOnIntro)),
            rows = list(from.rowsLength()) { all.automations.inAutomationsCard(from.rows(inFeaturesReviewDetailCanGoOnRows, it)) },
            incomplete = from.incomplete(inFeaturesReviewDetailCanGoOnIncomplete)?.let { all.sentences.inSentencesSentence(it) },
        )
        FlatInFeaturesReviewDetailVariant.Reminders -> ReviewDetailOfFeatures.Reminders(
            title = all.sentences.inSentencesSentence(from.title(inFeaturesReviewDetailRemindersTitle)),
            intro = all.sentences.inSentencesSentence(from.intro(inFeaturesReviewDetailRemindersIntro)),
            rows = list(from.remindersRowsLength()) { inFeaturesReviewReminder(from.remindersRows(inFeaturesReviewDetailRemindersRemindersRows, it)) },
            isReading = from.isReading(),
            canReadMore = from.canReadMore(),
            incomplete = from.incomplete(inFeaturesReviewDetailRemindersIncomplete)?.let { all.sentences.inSentencesSentence(it) },
        )
        else -> throw BadBytes("ReviewDetailOfFeatures $variant")
    }

    fun inFeaturesReviewReminder(from: FlatInFeaturesReviewReminder): ReviewReminderOfFeatures = ReviewReminderOfFeatures(
        fonso = from.fonso()?.let { FonsoId(it) },
        heading = from.heading(inFeaturesReviewReminderHeading)?.let { all.sentences.inSentencesSentence(it) },
        text = from.text(inFeaturesReviewReminderText)?.let { all.sentences.inSentencesSentence(it) },
        outcome = all.sentences.inSentencesSentence(from.outcome(inFeaturesReviewReminderOutcome)),
    )

    fun inFeaturesHeldAutomation(from: FlatInFeaturesHeldAutomation): HeldAutomationOfFeatures = HeldAutomationOfFeatures(
        key = all.automations.inAutomationsAutomationKey(from.key(inFeaturesHeldAutomationKey)),
        label = all.sentences.inSentencesSentence(from.label(inFeaturesHeldAutomationLabel)),
        causes = list(from.causesLength()) { all.causes.inCausesTrouble(from.causes(inFeaturesHeldAutomationCauses, it)) },
        isOnCard = from.isOnCard(),
    )

    fun inFeaturesRowExplanation(from: FlatInFeaturesRowExplanation): RowExplanationOfFeatures = RowExplanationOfFeatures(
        key = all.automations.inAutomationsAutomationKey(from.key(inFeaturesRowExplanationKey)),
        trouble = all.causes.inCausesTrouble(from.trouble(inFeaturesRowExplanationTrouble)),
    )

    fun inFeaturesProjectPage(from: FlatInFeaturesProjectPage, last: ProjectPageOfFeatures? = null): ProjectPageOfFeatures = ProjectPageOfFeatures(
        page = if (from.pageSame()) before(last).page else all.project.inProjectPage(from.page(inFeaturesProjectPagePage)),
        mark = from.mark(),
        fonsos = if (from.fonsosSame()) before(last).fonsos else list(from.fonsosLength()) { all.feature.fonso(from.fonsos(inFeaturesProjectPageFonsos, it)) },
        words = if (from.wordsSame()) before(last).words else inFeaturesProjectWords(from.words(inFeaturesProjectPageWords)),
    )

    fun inFeaturesProjectWords(from: FlatInFeaturesProjectWords): ProjectWordsOfFeatures = ProjectWordsOfFeatures(
        page = all.packagewords.inPackagewordsProjectSays(from.page(inFeaturesProjectWordsPage)),
        kinds = from.kinds(inFeaturesProjectWordsKinds)?.let { all.packagewords.inPackagewordsListSays(it) },
        packs = from.packs(inFeaturesProjectWordsPacks)?.let { all.packagewords.inPackagewordsListSays(it) },
        sheet = from.sheet(inFeaturesProjectWordsSheet)?.let { all.packagewords.inPackagewordsSheetSays(it) },
        roles = list(from.rolesLength()) { pairOfFonsoIdAndInSentencesSentence(from.roles(inFeaturesProjectWordsRoles, it)) },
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
        summaryTrouble = if (from.summaryTroubleSame()) before(last).summaryTrouble else from.summaryTrouble(inFeaturesContextTabSummaryTrouble)?.let { all.causes.inCausesTrouble(it) },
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
        words = if (from.wordsSame()) before(last).words else inFeaturesCatalogWords(from.words(inFeaturesCatalogPageWords), last?.words),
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

    fun inFeaturesCatalogWords(from: FlatInFeaturesCatalogWords, last: CatalogWordsOfFeatures? = null): CatalogWordsOfFeatures = CatalogWordsOfFeatures(
        list = if (from.listSame()) before(last).list else all.packagewords.inPackagewordsCatalogSays(from.list(inFeaturesCatalogWordsList)),
        filters = if (from.filtersSame()) before(last).filters else list(from.filtersLength()) { all.sentences.inSentencesSentence(from.filters(inFeaturesCatalogWordsFilters, it)) },
        rows = if (from.rowsSame()) before(last).rows else list(from.rowsLength()) { inFeaturesRowWords(from.rows(inFeaturesCatalogWordsRows, it)) },
        topics = if (from.topicsSame()) before(last).topics else list(from.topicsLength()) { inFeaturesPluginTopic(from.topics(inFeaturesCatalogWordsTopics, it)) },
        `package` = if (from.packageItSame()) before(last).`package` else from.packageIt(inFeaturesCatalogWordsPackageIt)?.let { all.packagewords.inPackagewordsCatalogPackageSays(it) },
        missing = list(from.missingLength()) { all.sentences.inSentencesSentence(from.missing(inFeaturesCatalogWordsMissing, it)) },
        underWay = list(from.underWayLength()) { all.packagewords.inPackagewordsUnderWaySays(from.underWay(inFeaturesCatalogWordsUnderWay, it)) },
        install = if (from.installSame()) before(last).install else from.install(inFeaturesCatalogWordsInstall)?.let { all.packagewords.inPackagewordsInstallSays(it) },
        review = if (from.reviewSame()) before(last).review else from.review(inFeaturesCatalogWordsReview)?.let { all.packagewords.inPackagewordsReviewSays(it) },
        text = if (from.textSame()) before(last).text else from.text(inFeaturesCatalogWordsText)?.let { all.packagewords.inPackagewordsTextSays(it) },
    )

    fun inFeaturesRowWords(from: FlatInFeaturesRowWords): RowWordsOfFeatures = RowWordsOfFeatures(
        row = all.packagewords.inPackagewordsRowSays(from.row(inFeaturesRowWordsRow)),
        inUse = from.inUse(inFeaturesRowWordsInUse)?.let { all.packagewords.inPackagewordsRowSays(it) },
        topic = if (from.hasTopic()) all.packagewords.inPackagewordsCategory(from.topic()) else null,
    )

    fun inFeaturesPluginTopic(from: FlatInFeaturesPluginTopic): PluginTopicOfFeatures = PluginTopicOfFeatures(
        category = all.packagewords.inPackagewordsCategory(from.category()),
        code = from.code(),
        label = all.sentences.inSentencesSentence(from.label(inFeaturesPluginTopicLabel)),
        examples = from.examples(inFeaturesPluginTopicExamples)?.let { all.packagewords.inPackagewordsLine(it) },
    )

    fun inFeaturesConnectionsPage(from: FlatInFeaturesConnectionsPage, last: ConnectionsPageOfFeatures? = null): ConnectionsPageOfFeatures = ConnectionsPageOfFeatures(
        at = inFeaturesConnectionsAt(from.at(inFeaturesConnectionsPageAt)),
        list = if (from.listSame()) before(last).list else all.connections.inConnectionsListPage(from.list(inFeaturesConnectionsPageList)),
        one = if (from.oneSame()) before(last).one else from.one(inFeaturesConnectionsPageOne)?.let { all.connections.inConnectionsConnectionPage(it) },
        problemExplanation = from.problemExplanation(inFeaturesConnectionsPageProblemExplanation)?.let { all.causes.inCausesTrouble(it) },
        changeExplanation = from.changeExplanation(inFeaturesConnectionsPageChangeExplanation)?.let { all.causes.inCausesTrouble(it) },
        draftExplanation = from.draftExplanation(inFeaturesConnectionsPageDraftExplanation)?.let { all.causes.inCausesTrouble(it) },
        tools = if (from.toolsSame()) before(last).tools else from.tools(inFeaturesConnectionsPageTools)?.let { all.connections.inConnectionsToolsPage(it) },
        history = if (from.historySame()) before(last).history else from.history(inFeaturesConnectionsPageHistory)?.let { all.connections.inConnectionsHistoryPage(it) },
        draft = if (from.draftSame()) before(last).draft else from.draft(inFeaturesConnectionsPageDraft)?.let { all.connections.inConnectionsDraftPage(it) },
        onlyHere = from.onlyHere(inFeaturesConnectionsPageOnlyHere)?.let { all.connections.inConnectionsOnlyHere(it) },
        ruleSheet = if (from.ruleSheetSame()) before(last).ruleSheet else from.ruleSheet(inFeaturesConnectionsPageRuleSheet)?.let { all.connections.inConnectionsRuleSheet(it) },
        cannotSign = from.cannotSign(inFeaturesConnectionsPageCannotSign)?.let { all.approval.inApprovalNotHere(it) },
        sharing = from.sharing(inFeaturesConnectionsPageSharing)?.let { all.connections.inConnectionsRuleSharing(it) },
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
            cardPage = inFeaturesCardPage(from.cardPage(inFeaturesRecoveryPageCardCardPage), (last as? RecoveryPageOfFeatures.Card)?.cardPage),
        )
        FlatInFeaturesRecoveryPageVariant.File -> RecoveryPageOfFeatures.File(
            filePage = inFeaturesFilePage(from.filePage(inFeaturesRecoveryPageFileFilePage), (last as? RecoveryPageOfFeatures.File)?.filePage),
        )
        else -> throw BadBytes("RecoveryPageOfFeatures $variant")
    }

    fun inFeaturesCardPage(from: FlatInFeaturesCardPage, last: CardPageOfFeatures? = null): CardPageOfFeatures = CardPageOfFeatures(
        computer = ComputerKey(from.computer()),
        name = from.name(inFeaturesCardPageName)?.let { all.views.computerName(it) },
        card = from.card(),
        now = inFeaturesCardNow(from.now(inFeaturesCardPageNow), last?.now),
    )

    fun inFeaturesCardNow(from: FlatInFeaturesCardNow, last: CardNowOfFeatures? = null): CardNowOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesCardNowVariant.Reading -> CardNowOfFeatures.Reading
        FlatInFeaturesCardNowVariant.NotRead -> CardNowOfFeatures.NotRead
        FlatInFeaturesCardNowVariant.NoLongerOpen -> CardNowOfFeatures.NoLongerOpen
        FlatInFeaturesCardNowVariant.Is -> CardNowOfFeatures.Is(
            making = if (from.makingSame()) before((last as? CardNowOfFeatures.Is)).making else inFeaturesMakingNow(from.making(inFeaturesCardNowIsMaking)),
        )
        else -> throw BadBytes("CardNowOfFeatures $variant")
    }

    fun inFeaturesMakingNow(from: FlatInFeaturesMakingNow): MakingNowOfFeatures = MakingNowOfFeatures(
        page = all.recovery.inRecoveryPage(from.page(inFeaturesMakingNowPage)),
        shortKey = from.shortKey(),
        passkey = from.passkey(),
        remedy = from.remedy(inFeaturesMakingNowRemedy)?.let { all.views.computerName(it) },
        explanation = from.explanation(inFeaturesMakingNowExplanation)?.let { all.causes.inCausesTrouble(it) },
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
        run = if (from.runSame()) before(last).run else from.run(inFeaturesRestorePageRun)?.let { inFeaturesRestoreRun(it) },
        checklist = if (from.checklistSame()) before(last).checklist else from.checklist(inFeaturesRestorePageChecklist)?.let { inFeaturesRestoreChecklist(it) },
        notice = if (from.noticeSame()) before(last).notice else from.notice(inFeaturesRestorePageNotice)?.let { inFeaturesRestoreNotice(it) },
    )

    fun inFeaturesRestoreRun(from: FlatInFeaturesRestoreRun): RestoreRunOfFeatures = RestoreRunOfFeatures(
        id = from.id(),
        heading = all.sentences.inSentencesSentence(from.heading(inFeaturesRestoreRunHeading)),
        phase = from.phase(inFeaturesRestoreRunPhase)?.let { all.sentences.inSentencesSentence(it) },
        progress = from.progress(inFeaturesRestoreRunProgress)?.let { inFeaturesRestoreProgress(it) },
        causes = list(from.causesLength()) { inFeaturesRestoreCause(from.causes(inFeaturesRestoreRunCauses, it)) },
        unchanged = from.unchanged(inFeaturesRestoreRunUnchanged)?.let { all.sentences.inSentencesSentence(it) },
        lostRemoved = from.lostRemoved(inFeaturesRestoreRunLostRemoved)?.let { all.sentences.inSentencesSentence(it) },
        continuation = from.continuation(inFeaturesRestoreRunContinuation)?.let { all.sentences.inSentencesSentence(it) },
        isUnfinished = from.isUnfinished(),
        chats = from.chats(inFeaturesRestoreRunChats)?.let { all.sentences.inSentencesSentence(it) },
        parts = list(from.partsLength()) { inFeaturesRestorePart(from.parts(inFeaturesRestoreRunParts, it)) },
    )

    fun inFeaturesRestoreProgress(from: FlatInFeaturesRestoreProgress): RestoreProgressOfFeatures = RestoreProgressOfFeatures(
        text = all.sentences.inSentencesSentence(from.text(inFeaturesRestoreProgressText)),
        done = from.done(),
        total = from.total(),
    )

    fun inFeaturesRestoreCause(from: FlatInFeaturesRestoreCause): RestoreCauseOfFeatures = RestoreCauseOfFeatures(
        text = all.sentences.inSentencesSentence(from.text(inFeaturesRestoreCauseText)),
        advice = from.advice(inFeaturesRestoreCauseAdvice)?.let { all.sentences.inSentencesSentence(it) },
        step = from.step(inFeaturesRestoreCauseStep)?.let { all.causes.inCausesLeads(it) },
    )

    fun inFeaturesRestorePart(from: FlatInFeaturesRestorePart): RestorePartOfFeatures = RestorePartOfFeatures(
        name = all.sentences.inSentencesSentence(from.name(inFeaturesRestorePartName)),
        state = from.state(inFeaturesRestorePartState)?.let { all.sentences.inSentencesSentence(it) },
        isBack = from.isBack(),
        progress = from.progress(inFeaturesRestorePartProgress)?.let { inFeaturesRestoreProgress(it) },
        causes = list(from.causesLength()) { inFeaturesRestoreCause(from.causes(inFeaturesRestorePartCauses, it)) },
    )

    fun inFeaturesRestoreChecklist(from: FlatInFeaturesRestoreChecklist): RestoreChecklistOfFeatures = RestoreChecklistOfFeatures(
        run = from.run(),
        heading = all.sentences.inSentencesSentence(from.heading(inFeaturesRestoreChecklistHeading)),
        rows = list(from.rowsLength()) { inFeaturesRestoreTask(from.rows(inFeaturesRestoreChecklistRows, it)) },
    )

    fun inFeaturesRestoreTask(from: FlatInFeaturesRestoreTask): RestoreTaskOfFeatures = RestoreTaskOfFeatures(
        id = from.id(),
        canTick = from.canTick(),
        done = if (from.hasDone()) from.done() else null,
        pending = from.pending(),
        causes = list(from.causesLength()) { inFeaturesRestoreCause(from.causes(inFeaturesRestoreTaskCauses, it)) },
    )

    fun inFeaturesRestoreNotice(from: FlatInFeaturesRestoreNotice): RestoreNoticeOfFeatures = RestoreNoticeOfFeatures(
        text = all.sentences.inSentencesSentence(from.text(inFeaturesRestoreNoticeText)),
        causes = list(from.causesLength()) { inFeaturesRestoreCause(from.causes(inFeaturesRestoreNoticeCauses, it)) },
    )

    fun inFeaturesComputerDevicesPage(from: FlatInFeaturesComputerDevicesPage, last: ComputerDevicesPageOfFeatures? = null): ComputerDevicesPageOfFeatures = ComputerDevicesPageOfFeatures(
        computer = ComputerKey(from.computer()),
        status = inFeaturesDevicesStatus(from.status(inFeaturesComputerDevicesPageStatus)),
        section = if (from.sectionSame()) before(last).section else from.section(inFeaturesComputerDevicesPageSection)?.let { inFeaturesDevicesSection(it) },
        approvalKey = if (from.approvalKeySame()) before(last).approvalKey else from.approvalKey(inFeaturesComputerDevicesPageApprovalKey)?.let { inFeaturesApprovalKeyCard(it) },
        busy = from.busy(),
        confirmation = from.confirmation(inFeaturesComputerDevicesPageConfirmation)?.let { inFeaturesDevicesConfirmation(it) },
        outcome = from.outcome(inFeaturesComputerDevicesPageOutcome)?.let { inFeaturesDevicesOutcome(it) },
    )

    fun inFeaturesDevicesStatus(from: FlatInFeaturesDevicesStatus): DevicesStatusOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesDevicesStatusVariant.Waiting -> DevicesStatusOfFeatures.Waiting(
            devicesBlocked = inFeaturesDevicesBlocked(from.devicesBlocked(inFeaturesDevicesStatusWaitingDevicesBlocked)),
        )
        FlatInFeaturesDevicesStatusVariant.Unsupported -> DevicesStatusOfFeatures.Unsupported
        FlatInFeaturesDevicesStatusVariant.Current -> DevicesStatusOfFeatures.Current
        else -> throw BadBytes("DevicesStatusOfFeatures $variant")
    }

    fun inFeaturesDevicesBlocked(from: FlatInFeaturesDevicesBlocked): DevicesBlockedOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesDevicesBlockedVariant.Offline -> DevicesBlockedOfFeatures.Offline
        FlatInFeaturesDevicesBlockedVariant.NoPhoneProof -> DevicesBlockedOfFeatures.NoPhoneProof
        FlatInFeaturesDevicesBlockedVariant.Identity -> DevicesBlockedOfFeatures.Identity
        FlatInFeaturesDevicesBlockedVariant.NoReading -> DevicesBlockedOfFeatures.NoReading
        FlatInFeaturesDevicesBlockedVariant.MissingOperation -> DevicesBlockedOfFeatures.MissingOperation
        FlatInFeaturesDevicesBlockedVariant.Offer -> DevicesBlockedOfFeatures.Offer(devicesOffer = inFeaturesDevicesOffer(from.devicesOffer()))
        FlatInFeaturesDevicesBlockedVariant.NoApprovalKey -> DevicesBlockedOfFeatures.NoApprovalKey
        FlatInFeaturesDevicesBlockedVariant.Busy -> DevicesBlockedOfFeatures.Busy
        FlatInFeaturesDevicesBlockedVariant.RefreshNeedsCheck -> DevicesBlockedOfFeatures.RefreshNeedsCheck
        FlatInFeaturesDevicesBlockedVariant.Unsettled -> DevicesBlockedOfFeatures.Unsettled
        else -> throw BadBytes("DevicesBlockedOfFeatures $variant")
    }

    fun inFeaturesDevicesOffer(number: Int): DevicesOfferOfFeatures = DevicesOfferOfFeatures.entries[number]

    fun inFeaturesDevicesSection(from: FlatInFeaturesDevicesSection): DevicesSectionOfFeatures = DevicesSectionOfFeatures(
        title = all.sentences.inSentencesSentence(from.title(inFeaturesDevicesSectionTitle)),
        rename = from.rename(inFeaturesDevicesSectionRename)?.let { inFeaturesDevicesRename(it) },
        rows = list(from.rowsLength()) { inFeaturesDevicesRow(from.rows(inFeaturesDevicesSectionRows, it)) },
        links = list(from.linksLength()) { inFeaturesDevicesLink(from.links(inFeaturesDevicesSectionLinks, it)) },
        lines = list(from.linesLength()) { all.sentences.inSentencesSentence(from.lines(inFeaturesDevicesSectionLines, it)) },
    )

    fun inFeaturesDevicesRename(from: FlatInFeaturesDevicesRename): DevicesRenameOfFeatures = DevicesRenameOfFeatures(
        label = all.sentences.inSentencesSentence(from.label(inFeaturesDevicesRenameLabel)),
        main = from.main(inFeaturesDevicesRenameMain)?.let { all.sentences.inSentencesSentence(it) },
        name = from.name(),
        noName = all.sentences.inSentencesSentence(from.noName(inFeaturesDevicesRenameNoName)),
        button = from.button(inFeaturesDevicesRenameButton)?.let { inFeaturesDevicesButton(it) },
        why = from.why(inFeaturesDevicesRenameWhy)?.let { all.sentences.inSentencesSentence(it) },
        blocked = from.blocked(inFeaturesDevicesRenameBlocked)?.let { inFeaturesDevicesBlocked(it) },
        ask = all.sentences.inSentencesSentence(from.ask(inFeaturesDevicesRenameAsk)),
        text = all.sentences.inSentencesSentence(from.text(inFeaturesDevicesRenameText)),
        save = all.sentences.inSentencesSentence(from.save(inFeaturesDevicesRenameSave)),
        cancel = all.sentences.inSentencesSentence(from.cancel(inFeaturesDevicesRenameCancel)),
    )

    fun inFeaturesDevicesButton(from: FlatInFeaturesDevicesButton): DevicesButtonOfFeatures = DevicesButtonOfFeatures(
        label = all.sentences.inSentencesSentence(from.label(inFeaturesDevicesButtonLabel)),
        handle = if (from.hasHandle()) from.handle() else null,
    )

    fun inFeaturesDevicesRow(from: FlatInFeaturesDevicesRow): DevicesRowOfFeatures = DevicesRowOfFeatures(
        fingerprint = from.fingerprint(),
        duplicateName = from.duplicateName(),
        icon = inFeaturesDevicesIcon(from.icon()),
        name = all.sentences.inSentencesSentence(from.name(inFeaturesDevicesRowName)),
        details = list(from.detailsLength()) { all.sentences.inSentencesSentence(from.details(inFeaturesDevicesRowDetails, it)) },
        button = from.button(inFeaturesDevicesRowButton)?.let { inFeaturesDevicesButton(it) },
        why = from.why(inFeaturesDevicesRowWhy)?.let { all.sentences.inSentencesSentence(it) },
        blocked = from.blocked(inFeaturesDevicesRowBlocked)?.let { inFeaturesDevicesBlocked(it) },
    )

    fun inFeaturesDevicesIcon(number: Int): DevicesIconOfFeatures = DevicesIconOfFeatures.entries[number]

    fun inFeaturesDevicesLink(from: FlatInFeaturesDevicesLink): DevicesLinkOfFeatures = DevicesLinkOfFeatures(
        left = from.left(),
        right = from.right(),
        text = all.sentences.inSentencesSentence(from.text(inFeaturesDevicesLinkText)),
        button = from.button(inFeaturesDevicesLinkButton)?.let { inFeaturesDevicesButton(it) },
        why = from.why(inFeaturesDevicesLinkWhy)?.let { all.sentences.inSentencesSentence(it) },
        blocked = from.blocked(inFeaturesDevicesLinkBlocked)?.let { inFeaturesDevicesBlocked(it) },
    )

    fun inFeaturesApprovalKeyCard(from: FlatInFeaturesApprovalKeyCard): ApprovalKeyCardOfFeatures = ApprovalKeyCardOfFeatures(
        canPress = from.canPress(),
        isUnderWay = from.isUnderWay(),
        words = all.approvalwords.inApprovalwordsAskAgainWords(from.words(inFeaturesApprovalKeyCardWords)),
    )

    fun inFeaturesDevicesConfirmation(from: FlatInFeaturesDevicesConfirmation): DevicesConfirmationOfFeatures = DevicesConfirmationOfFeatures(
        handle = from.handle(),
        computer = inFeaturesDevicesPeer(from.computer(inFeaturesDevicesConfirmationComputer)),
        target = inFeaturesDevicesPeer(from.target(inFeaturesDevicesConfirmationTarget)),
        check = from.check(),
        title = all.sentences.inSentencesSentence(from.title(inFeaturesDevicesConfirmationTitle)),
        texts = list(from.textsLength()) { all.sentences.inSentencesSentence(from.texts(inFeaturesDevicesConfirmationTexts, it)) },
        yes = all.sentences.inSentencesSentence(from.yes(inFeaturesDevicesConfirmationYes)),
        no = all.sentences.inSentencesSentence(from.no(inFeaturesDevicesConfirmationNo)),
    )

    fun inFeaturesDevicesPeer(from: FlatInFeaturesDevicesPeer): DevicesPeerOfFeatures = DevicesPeerOfFeatures(
        fingerprint = from.fingerprint(),
        name = from.name(),
        duplicateName = from.duplicateName(),
    )

    fun inFeaturesDevicesOutcome(from: FlatInFeaturesDevicesOutcome): DevicesOutcomeOfFeatures = DevicesOutcomeOfFeatures(
        computer = inFeaturesDevicesPeer(from.computer(inFeaturesDevicesOutcomeComputer)),
        action = inFeaturesDevicesAction(from.action(inFeaturesDevicesOutcomeAction)),
        name = from.name(),
        result = inFeaturesDevicesResult(from.result(inFeaturesDevicesOutcomeResult)),
        text = from.text(inFeaturesDevicesOutcomeText)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inFeaturesDevicesAction(from: FlatInFeaturesDevicesAction): DevicesActionOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesDevicesActionVariant.Rename -> DevicesActionOfFeatures.Rename
        FlatInFeaturesDevicesActionVariant.Unpair -> DevicesActionOfFeatures.Unpair(
            target = inFeaturesDevicesPeer(from.target(inFeaturesDevicesActionUnpairTarget)),
            check = from.check(),
        )
        FlatInFeaturesDevicesActionVariant.Introduce -> DevicesActionOfFeatures.Introduce(
            left = inFeaturesDevicesPeer(from.left(inFeaturesDevicesActionIntroduceLeft)),
            right = inFeaturesDevicesPeer(from.right(inFeaturesDevicesActionIntroduceRight)),
        )
        else -> throw BadBytes("DevicesActionOfFeatures $variant")
    }

    fun inFeaturesDevicesResult(from: FlatInFeaturesDevicesResult): DevicesResultOfFeatures = when (val variant = from.variant()) {
        FlatInFeaturesDevicesResultVariant.Confirmed -> DevicesResultOfFeatures.Confirmed
        FlatInFeaturesDevicesResultVariant.Cancelled -> DevicesResultOfFeatures.Cancelled
        FlatInFeaturesDevicesResultVariant.NotSent -> DevicesResultOfFeatures.NotSent(devicesNotSent = inFeaturesDevicesNotSent(from.devicesNotSent()))
        FlatInFeaturesDevicesResultVariant.Refused -> DevicesResultOfFeatures.Refused(devicesRefusal = inFeaturesDevicesRefusal(from.devicesRefusal()))
        FlatInFeaturesDevicesResultVariant.Unknown -> DevicesResultOfFeatures.Unknown
        else -> throw BadBytes("DevicesResultOfFeatures $variant")
    }

    fun inFeaturesDevicesNotSent(number: Int): DevicesNotSentOfFeatures = DevicesNotSentOfFeatures.entries[number]

    fun inFeaturesDevicesRefusal(number: Int): DevicesRefusalOfFeatures = DevicesRefusalOfFeatures.entries[number]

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

    private fun pairOfComputerKeyAndComputerName(from: FlatPairOfComputerKeyAndComputerName) = Pair(ComputerKey(from.first()), all.views.computerName(from.second(pairOfComputerKeyAndComputerNameSecond)))

    private fun pairOfComputerKeyAndInApprovalNotHere(from: FlatPairOfComputerKeyAndInApprovalNotHere) = Pair(ComputerKey(from.first()), all.approval.inApprovalNotHere(from.second(pairOfComputerKeyAndInApprovalNotHereSecond)))

    private fun pairOfComputerKeyAndInInstallAsked(from: FlatPairOfComputerKeyAndInInstallAsked) = Pair(ComputerKey(from.first()), all.install.inInstallAsked(from.second(pairOfComputerKeyAndInInstallAskedSecond)))

    private fun pairOfComputerKeyAndInProgramsProgram(from: FlatPairOfComputerKeyAndInProgramsProgram) = Pair(ComputerKey(from.first()), all.programs.inProgramsProgram(from.second(pairOfComputerKeyAndInProgramsProgramSecond)))

    private fun pairOfFonsoIdAndFace(from: FlatPairOfFonsoIdAndFace) = Pair(FonsoId(from.first()), all.views.face(from.second(pairOfFonsoIdAndFaceSecond)))

    private fun pairOfFonsoIdAndInSentencesSentence(from: FlatPairOfFonsoIdAndInSentencesSentence) = Pair(FonsoId(from.first()), all.sentences.inSentencesSentence(from.second(pairOfFonsoIdAndInSentencesSentenceSecond)))

    private fun pairOfInHistoryWhoseAndInSentencesSentence(from: FlatPairOfInHistoryWhoseAndInSentencesSentence) = Pair(all.history.inHistoryWhose(from.first()), all.sentences.inSentencesSentence(from.second(pairOfInHistoryWhoseAndInSentencesSentenceSecond)))
}
