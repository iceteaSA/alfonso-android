// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.approvalwords.AskAgainWords as AskAgainWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.AuthorWords as AuthorWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.ChangeWords as ChangeWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.ChangedByWords as ChangedByWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.CheckTitle as CheckTitleOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.CheckWords as CheckWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.ComparisonWords as ComparisonWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.Covers as CoversOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.CrossedRow as CrossedRowOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.DestinationWords as DestinationWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.Details as DetailsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.Device as DeviceOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.EntryWords as EntryWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.FieldWords as FieldWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.FolderPart as FolderPartOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.FolderWords as FolderWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.GlanceWords as GlanceWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.Head as HeadOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.Heading as HeadingOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.Headline as HeadlineOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.InstallRequestWords as InstallRequestWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.InstallWords as InstallWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.LabelledWords as LabelledWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.LeftOut as LeftOutOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.MediaWords as MediaWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.NoteWords as NoteWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.OptionWords as OptionWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.PermissionRow as PermissionRowOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.PermissionWords as PermissionWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.PolicyWords as PolicyWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.ProgramWords as ProgramWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.RecoveryTransferWords as RecoveryTransferWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.RequestProgramWords as RequestProgramWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.RequestWords as RequestWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.RollbackWords as RollbackWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.RowWords as RowWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.SectionWords as SectionWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.SettingValue as SettingValueOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.SettingsWords as SettingsWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.SettledWords as SettledWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.Shown as ShownOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.SignedPermission as SignedPermissionOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.SignedWords as SignedWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.SpendsFor as SpendsForOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.StartWords as StartWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.TextWords as TextWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.TicksWords as TicksWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.VaultHoldWords as VaultHoldWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.approvalwords.VaultWords as VaultWordsOfApprovalwords
import io.cortexkit.alfonso.bridge.flat.ApprovalCard as FlatApprovalCard
import io.cortexkit.alfonso.bridge.flat.ApprovalSentenceSlot as FlatApprovalSentenceSlot
import io.cortexkit.alfonso.bridge.flat.InApprovalCardText as FlatInApprovalCardText
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsAskAgainWords as FlatInApprovalwordsAskAgainWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsAuthorWords as FlatInApprovalwordsAuthorWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsChangeWords as FlatInApprovalwordsChangeWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsChangedByWords as FlatInApprovalwordsChangedByWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsCheckTitle as FlatInApprovalwordsCheckTitle
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsCheckTitleVariant as FlatInApprovalwordsCheckTitleVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsCheckWords as FlatInApprovalwordsCheckWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsComparisonWords as FlatInApprovalwordsComparisonWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsCovers as FlatInApprovalwordsCovers
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsCoversVariant as FlatInApprovalwordsCoversVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsCrossedRow as FlatInApprovalwordsCrossedRow
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsDestinationWords as FlatInApprovalwordsDestinationWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsDetails as FlatInApprovalwordsDetails
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsEntryWords as FlatInApprovalwordsEntryWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsFieldWords as FlatInApprovalwordsFieldWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsFolderPart as FlatInApprovalwordsFolderPart
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsFolderWords as FlatInApprovalwordsFolderWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsGlanceWords as FlatInApprovalwordsGlanceWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsHead as FlatInApprovalwordsHead
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsHeading as FlatInApprovalwordsHeading
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsHeadline as FlatInApprovalwordsHeadline
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsHeadlineVariant as FlatInApprovalwordsHeadlineVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsInstallRequestWords as FlatInApprovalwordsInstallRequestWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsInstallWords as FlatInApprovalwordsInstallWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsLabelledWords as FlatInApprovalwordsLabelledWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsLeftOut as FlatInApprovalwordsLeftOut
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsMediaWords as FlatInApprovalwordsMediaWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsNoteWords as FlatInApprovalwordsNoteWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsOptionWords as FlatInApprovalwordsOptionWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsPermissionRow as FlatInApprovalwordsPermissionRow
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsPermissionWords as FlatInApprovalwordsPermissionWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsPolicyWords as FlatInApprovalwordsPolicyWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsProgramWords as FlatInApprovalwordsProgramWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsRecoveryTransferWords as FlatInApprovalwordsRecoveryTransferWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsRequestProgramWords as FlatInApprovalwordsRequestProgramWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsRequestWords as FlatInApprovalwordsRequestWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsRollbackWords as FlatInApprovalwordsRollbackWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsRowWords as FlatInApprovalwordsRowWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsSectionWords as FlatInApprovalwordsSectionWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsSettingValue as FlatInApprovalwordsSettingValue
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsSettingValueVariant as FlatInApprovalwordsSettingValueVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsSettingsWords as FlatInApprovalwordsSettingsWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsSettledWords as FlatInApprovalwordsSettledWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsShown as FlatInApprovalwordsShown
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsSignedPermission as FlatInApprovalwordsSignedPermission
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsSignedWords as FlatInApprovalwordsSignedWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsSpendsFor as FlatInApprovalwordsSpendsFor
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsStartWords as FlatInApprovalwordsStartWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsTextWords as FlatInApprovalwordsTextWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsTicksWords as FlatInApprovalwordsTicksWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsVaultHoldWords as FlatInApprovalwordsVaultHoldWords
import io.cortexkit.alfonso.bridge.flat.InApprovalwordsVaultWords as FlatInApprovalwordsVaultWords
import io.cortexkit.alfonso.bridge.flat.InSentencesSentence as FlatInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.PairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue as FlatPairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue
import io.cortexkit.alfonso.bridge.flat.PairOfInSentencesSentenceAndInSentencesSentence as FlatPairOfInSentencesSentenceAndInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.PairOfInSentencesSentenceAndListNamed14InOrder as FlatPairOfInSentencesSentenceAndListNamed14InOrder
import io.cortexkit.alfonso.bridge.flat.PairOfListNamed582InOrderAndListNamed582InOrder as FlatPairOfListNamed582InOrderAndListNamed582InOrder

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ApprovalwordsReader(private val all: DownReader) {
    private val inApprovalwordsAskAgainWordsAskAgain = FlatInSentencesSentence()
    private val inApprovalwordsAskAgainWordsFailed = FlatInSentencesSentence()
    private val inApprovalwordsAskAgainWordsNote = FlatInApprovalwordsHeading()
    private val inApprovalwordsAuthorWordsLine = FlatInSentencesSentence()
    private val inApprovalwordsAuthorWordsWrote = FlatInSentencesSentence()
    private val inApprovalwordsChangeWordsApplies = FlatInSentencesSentence()
    private val inApprovalwordsChangeWordsChangedBy = FlatInApprovalwordsChangedByWords()
    private val inApprovalwordsChangeWordsFrom = FlatInSentencesSentence()
    private val inApprovalwordsChangeWordsLoosens = FlatInSentencesSentence()
    private val inApprovalwordsChangeWordsModule = FlatInSentencesSentence()
    private val inApprovalwordsChangeWordsSources = FlatPairOfInSentencesSentenceAndInSentencesSentence()
    private val inApprovalwordsChangeWordsTitle = FlatInSentencesSentence()
    private val inApprovalwordsChangeWordsTo = FlatInSentencesSentence()
    private val inApprovalwordsChangeWordsValues = FlatPairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue()
    private val inApprovalwordsChangedByWordsAuthors = FlatInApprovalwordsAuthorWords()
    private val inApprovalwordsChangedByWordsOthers = FlatInSentencesSentence()
    private val inApprovalwordsCheckTitleAppSentence = FlatInSentencesSentence()
    private val inApprovalwordsCheckTitleCardTitle = FlatInApprovalCardText()
    private val inApprovalwordsCheckWordsLine = FlatInSentencesSentence()
    private val inApprovalwordsCheckWordsTitle = FlatInApprovalwordsCheckTitle()
    private val inApprovalwordsComparisonWordsRest = FlatInSentencesSentence()
    private val inApprovalwordsComparisonWordsRows = FlatApprovalSentenceSlot()
    private val inApprovalwordsComparisonWordsTitle = FlatInSentencesSentence()
    private val inApprovalwordsCrossedRowAmounts = FlatInSentencesSentence()
    private val inApprovalwordsCrossedRowCovers = FlatInApprovalwordsCovers()
    private val inApprovalwordsCrossedRowTitle = FlatInSentencesSentence()
    private val inApprovalwordsDestinationWordsKeyPlace = FlatInSentencesSentence()
    private val inApprovalwordsDestinationWordsTitle = FlatInSentencesSentence()
    private val inApprovalwordsDetailsCapabilities = FlatInSentencesSentence()
    private val inApprovalwordsDetailsComparison = FlatInApprovalwordsComparisonWords()
    private val inApprovalwordsDetailsInTheirWords = FlatInSentencesSentence()
    private val inApprovalwordsDetailsKeepsRunning = FlatInSentencesSentence()
    private val inApprovalwordsDetailsSignIn = FlatInApprovalwordsHeading()
    private val inApprovalwordsDetailsSource = FlatInSentencesSentence()
    private val inApprovalwordsDetailsTrial = FlatInSentencesSentence()
    private val inApprovalwordsEntryWordsAfter = FlatInApprovalwordsSettingValue()
    private val inApprovalwordsEntryWordsBefore = FlatInApprovalwordsSettingValue()
    private val inApprovalwordsEntryWordsTitle = FlatInSentencesSentence()
    private val inApprovalwordsFieldWordsHint = FlatInSentencesSentence()
    private val inApprovalwordsFieldWordsNote = FlatInSentencesSentence()
    private val inApprovalwordsFieldWordsSealed = FlatInSentencesSentence()
    private val inApprovalwordsFolderWordsButton = FlatInSentencesSentence()
    private val inApprovalwordsFolderWordsCovers = FlatInSentencesSentence()
    private val inApprovalwordsFolderWordsParts = FlatInApprovalwordsFolderPart()
    private val inApprovalwordsFolderWordsTitle = FlatInSentencesSentence()
    private val inApprovalwordsGlanceWordsAbove = FlatInSentencesSentence()
    private val inApprovalwordsGlanceWordsAskedOn = FlatInSentencesSentence()
    private val inApprovalwordsGlanceWordsCard = FlatApprovalCard()
    private val inApprovalwordsGlanceWordsLine = FlatInApprovalwordsHeadline()
    private val inApprovalwordsGlanceWordsPlace = FlatInSentencesSentence()
    private val inApprovalwordsHeadAskedOn = FlatInSentencesSentence()
    private val inApprovalwordsHeadFiledBy = FlatInSentencesSentence()
    private val inApprovalwordsHeadPlace = FlatInSentencesSentence()
    private val inApprovalwordsHeadTitle = FlatInSentencesSentence()
    private val inApprovalwordsHeadWork = FlatInSentencesSentence()
    private val inApprovalwordsHeadingLine = FlatInSentencesSentence()
    private val inApprovalwordsHeadingSpoken = FlatInSentencesSentence()
    private val inApprovalwordsHeadingTitle = FlatInSentencesSentence()
    private val inApprovalwordsHeadlineAppSentence = FlatInSentencesSentence()
    private val inApprovalwordsHeadlineCardTitle = FlatInApprovalCardText()
    private val inApprovalwordsInstallRequestWordsDestination = FlatInApprovalwordsDestinationWords()
    private val inApprovalwordsInstallRequestWordsLasts = FlatInSentencesSentence()
    private val inApprovalwordsInstallRequestWordsMethods = FlatInSentencesSentence()
    private val inApprovalwordsInstallRequestWordsSubject = FlatInSentencesSentence()
    private val inApprovalwordsInstallWordsAllows = FlatInSentencesSentence()
    private val inApprovalwordsInstallWordsCapabilities = FlatInSentencesSentence()
    private val inApprovalwordsInstallWordsComparison = FlatInApprovalwordsComparisonWords()
    private val inApprovalwordsInstallWordsRequests = FlatInApprovalwordsInstallRequestWords()
    private val inApprovalwordsInstallWordsRunsOn = FlatInSentencesSentence()
    private val inApprovalwordsInstallWordsSaysItself = FlatInSentencesSentence()
    private val inApprovalwordsInstallWordsSource = FlatInSentencesSentence()
    private val inApprovalwordsInstallWordsTrial = FlatInSentencesSentence()
    private val inApprovalwordsInstallWordsVersion = FlatInSentencesSentence()
    private val inApprovalwordsLabelledWordsLabel = FlatInSentencesSentence()
    private val inApprovalwordsLabelledWordsValue = FlatInSentencesSentence()
    private val inApprovalwordsLeftOutHeading = FlatInSentencesSentence()
    private val inApprovalwordsMediaWordsAskedBy = FlatInApprovalwordsLabelledWords()
    private val inApprovalwordsMediaWordsCost = FlatInApprovalwordsLabelledWords()
    private val inApprovalwordsMediaWordsCrossed = FlatInApprovalwordsCrossedRow()
    private val inApprovalwordsMediaWordsCrossedTitle = FlatInSentencesSentence()
    private val inApprovalwordsMediaWordsKind = FlatInSentencesSentence()
    private val inApprovalwordsMediaWordsMayCostMore = FlatInSentencesSentence()
    private val inApprovalwordsMediaWordsModel = FlatInApprovalwordsLabelledWords()
    private val inApprovalwordsMediaWordsOnlyThisOne = FlatInSentencesSentence()
    private val inApprovalwordsMediaWordsProject = FlatInApprovalwordsLabelledWords()
    private val inApprovalwordsNoteWordsNote = FlatInApprovalwordsHeading()
    private val inApprovalwordsNoteWordsOpenComputer = FlatInSentencesSentence()
    private val inApprovalwordsOptionWordsHint = FlatInSentencesSentence()
    private val inApprovalwordsOptionWordsPale = FlatInSentencesSentence()
    private val inApprovalwordsOptionWordsPermission = FlatInApprovalwordsPermissionWords()
    private val inApprovalwordsOptionWordsThenATap = FlatInSentencesSentence()
    private val inApprovalwordsOptionWordsTitle = FlatInSentencesSentence()
    private val inApprovalwordsOptionWordsWaits = FlatInSentencesSentence()
    private val inApprovalwordsPermissionRowAbilities = FlatApprovalSentenceSlot()
    private val inApprovalwordsPermissionRowDestination = FlatInApprovalwordsDestinationWords()
    private val inApprovalwordsPermissionRowEffects = FlatInSentencesSentence()
    private val inApprovalwordsPermissionRowHolder = FlatInSentencesSentence()
    private val inApprovalwordsPermissionRowMethods = FlatInSentencesSentence()
    private val inApprovalwordsPermissionRowResource = FlatInSentencesSentence()
    private val inApprovalwordsPermissionRowSignsIn = FlatInSentencesSentence()
    private val inApprovalwordsPermissionRowSubject = FlatInSentencesSentence()
    private val inApprovalwordsPermissionRowUnnamed = FlatInSentencesSentence()
    private val inApprovalwordsPermissionWordsComputers = FlatInSentencesSentence()
    private val inApprovalwordsPermissionWordsReplaces = FlatInSentencesSentence()
    private val inApprovalwordsPolicyWordsEntries = FlatInApprovalwordsEntryWords()
    private val inApprovalwordsPolicyWordsNote = FlatInSentencesSentence()
    private val inApprovalwordsPolicyWordsPrograms = FlatPairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue()
    private val inApprovalwordsPolicyWordsTitle = FlatInSentencesSentence()
    private val inApprovalwordsProgramWordsNote = FlatInSentencesSentence()
    private val inApprovalwordsProgramWordsPrograms = FlatInSentencesSentence()
    private val inApprovalwordsProgramWordsProject = FlatInSentencesSentence()
    private val inApprovalwordsProgramWordsTitle = FlatInSentencesSentence()
    private val inApprovalwordsProgramWordsWorktrees = FlatInSentencesSentence()
    private val inApprovalwordsRecoveryTransferWordsRows = FlatInApprovalwordsHeading()
    private val inApprovalwordsRecoveryTransferWordsTitle = FlatInSentencesSentence()
    private val inApprovalwordsRequestProgramWordsArguments = FlatInSentencesSentence()
    private val inApprovalwordsRequestProgramWordsComputer = FlatInSentencesSentence()
    private val inApprovalwordsRequestProgramWordsComputerName = FlatInSentencesSentence()
    private val inApprovalwordsRequestProgramWordsFile = FlatInSentencesSentence()
    private val inApprovalwordsRequestProgramWordsFolder = FlatInSentencesSentence()
    private val inApprovalwordsRequestProgramWordsPath = FlatInSentencesSentence()
    private val inApprovalwordsRequestWordsAskedFrom = FlatInSentencesSentence()
    private val inApprovalwordsRequestWordsDestination = FlatInApprovalwordsDestinationWords()
    private val inApprovalwordsRequestWordsExpects = FlatInSentencesSentence()
    private val inApprovalwordsRequestWordsProgram = FlatInApprovalwordsRequestProgramWords()
    private val inApprovalwordsRequestWordsSignsIn = FlatInSentencesSentence()
    private val inApprovalwordsRequestWordsSwitchIt = FlatInSentencesSentence()
    private val inApprovalwordsRequestWordsUndoable = FlatInSentencesSentence()
    private val inApprovalwordsRequestWordsUnreadable = FlatInSentencesSentence()
    private val inApprovalwordsRequestWordsWhy = FlatInSentencesSentence()
    private val inApprovalwordsRollbackWordsApprovedThen = FlatInApprovalwordsSettingValue()
    private val inApprovalwordsRollbackWordsOnDiskNow = FlatInApprovalwordsSettingValue()
    private val inApprovalwordsRollbackWordsTitle = FlatInSentencesSentence()
    private val inApprovalwordsRowWordsMore = FlatInSentencesSentence()
    private val inApprovalwordsRowWordsNoLongerFollows = FlatInSentencesSentence()
    private val inApprovalwordsRowWordsStaysOut = FlatInSentencesSentence()
    private val inApprovalwordsSectionWordsFull = FlatInSentencesSentence()
    private val inApprovalwordsSectionWordsLimit = FlatInSentencesSentence()
    private val inApprovalwordsSectionWordsMissing = FlatInSentencesSentence()
    private val inApprovalwordsSectionWordsRows = FlatInApprovalwordsRowWords()
    private val inApprovalwordsSettingValueAppSentence = FlatInSentencesSentence()
    private val inApprovalwordsSettingsWordsBeforeAndAfter = FlatPairOfInSentencesSentenceAndInSentencesSentence()
    private val inApprovalwordsSettingsWordsChanges = FlatInApprovalwordsChangeWords()
    private val inApprovalwordsSettingsWordsEffects = FlatInSentencesSentence()
    private val inApprovalwordsSettingsWordsEffectsTitle = FlatInSentencesSentence()
    private val inApprovalwordsSettingsWordsExact = FlatInSentencesSentence()
    private val inApprovalwordsSettingsWordsFiles = FlatPairOfInSentencesSentenceAndInSentencesSentence()
    private val inApprovalwordsSettingsWordsFilesTitle = FlatInSentencesSentence()
    private val inApprovalwordsSettingsWordsModules = FlatPairOfInSentencesSentenceAndListNamed14InOrder()
    private val inApprovalwordsSettingsWordsNoNote = FlatInSentencesSentence()
    private val inApprovalwordsSettingsWordsNotShown = FlatInSentencesSentence()
    private val inApprovalwordsSettingsWordsPolicies = FlatInApprovalwordsPolicyWords()
    private val inApprovalwordsSettingsWordsProgramsTitle = FlatInSentencesSentence()
    private val inApprovalwordsSettingsWordsProjectsTitle = FlatInSentencesSentence()
    private val inApprovalwordsSettingsWordsReplaces = FlatInSentencesSentence()
    private val inApprovalwordsSettingsWordsRollback = FlatInApprovalwordsRollbackWords()
    private val inApprovalwordsSettingsWordsSafety = FlatPairOfInSentencesSentenceAndInSentencesSentence()
    private val inApprovalwordsSettingsWordsStarts = FlatInApprovalwordsStartWords()
    private val inApprovalwordsSettledWordsAlwaysAllowed = FlatInSentencesSentence()
    private val inApprovalwordsSettledWordsAt = FlatInSentencesSentence()
    private val inApprovalwordsSettledWordsOpenNewer = FlatInSentencesSentence()
    private val inApprovalwordsSettledWordsReplaced = FlatInSentencesSentence()
    private val inApprovalwordsShownCard = FlatApprovalCard()
    private val inApprovalwordsShownContinueUntil = FlatInSentencesSentence()
    private val inApprovalwordsShownDanger = FlatInApprovalwordsHeading()
    private val inApprovalwordsShownDetails = FlatInApprovalwordsDetails()
    private val inApprovalwordsShownEnd = FlatInSentencesSentence()
    private val inApprovalwordsShownField = FlatInApprovalwordsFieldWords()
    private val inApprovalwordsShownFolderChoice = FlatInApprovalwordsFolderWords()
    private val inApprovalwordsShownHead = FlatInApprovalwordsHead()
    private val inApprovalwordsShownKeyNote = FlatInApprovalwordsNoteWords()
    private val inApprovalwordsShownLeftOut = FlatInApprovalwordsLeftOut()
    private val inApprovalwordsShownLine = FlatInSentencesSentence()
    private val inApprovalwordsShownLookalikes = FlatInSentencesSentence()
    private val inApprovalwordsShownMedia = FlatInApprovalwordsMediaWords()
    private val inApprovalwordsShownOnlyDecline = FlatInSentencesSentence()
    private val inApprovalwordsShownOpenPermissions = FlatInSentencesSentence()
    private val inApprovalwordsShownOptions = FlatInApprovalwordsOptionWords()
    private val inApprovalwordsShownPrograms = FlatInApprovalwordsProgramWords()
    private val inApprovalwordsShownQuestion = FlatInApprovalwordsHeading()
    private val inApprovalwordsShownSections = FlatInApprovalwordsSectionWords()
    private val inApprovalwordsShownSendAgain = FlatInSentencesSentence()
    private val inApprovalwordsShownSettled = FlatInApprovalwordsSettledWords()
    private val inApprovalwordsShownSigned = FlatInApprovalwordsSignedWords()
    private val inApprovalwordsShownSilence = FlatInSentencesSentence()
    private val inApprovalwordsShownSpendsFor = FlatInApprovalwordsSpendsFor()
    private val inApprovalwordsShownState = FlatInApprovalwordsHeading()
    private val inApprovalwordsShownTicks = FlatInApprovalwordsTicksWords()
    private val inApprovalwordsShownToRead = FlatInApprovalwordsTextWords()
    private val inApprovalwordsShownTryAgain = FlatInSentencesSentence()
    private val inApprovalwordsSignedPermissionComputers = FlatInSentencesSentence()
    private val inApprovalwordsSignedPermissionLasts = FlatInSentencesSentence()
    private val inApprovalwordsSignedPermissionReplaces = FlatInSentencesSentence()
    private val inApprovalwordsSignedPermissionRows = FlatInApprovalwordsPermissionRow()
    private val inApprovalwordsSignedWordsAskerNote = FlatInSentencesSentence()
    private val inApprovalwordsSignedWordsCovers = FlatInSentencesSentence()
    private val inApprovalwordsSignedWordsInstall = FlatInApprovalwordsInstallWords()
    private val inApprovalwordsSignedWordsLastsLong = FlatInApprovalwordsHeading()
    private val inApprovalwordsSignedWordsLengths = FlatApprovalSentenceSlot()
    private val inApprovalwordsSignedWordsLengthsTitle = FlatInSentencesSentence()
    private val inApprovalwordsSignedWordsNoYes = FlatInSentencesSentence()
    private val inApprovalwordsSignedWordsOpenSettings = FlatInSentencesSentence()
    private val inApprovalwordsSignedWordsPermissions = FlatInApprovalwordsSignedPermission()
    private val inApprovalwordsSignedWordsQuestion = FlatInApprovalwordsHeading()
    private val inApprovalwordsSignedWordsReach = FlatInSentencesSentence()
    private val inApprovalwordsSignedWordsRequests = FlatInApprovalwordsRequestWords()
    private val inApprovalwordsSignedWordsSettings = FlatInApprovalwordsSettingsWords()
    private val inApprovalwordsSignedWordsTransfer = FlatInApprovalwordsRecoveryTransferWords()
    private val inApprovalwordsSignedWordsVault = FlatInApprovalwordsVaultWords()
    private val inApprovalwordsSignedWordsYes = FlatInSentencesSentence()
    private val inApprovalwordsSpendsForCovers = FlatInApprovalwordsCovers()
    private val inApprovalwordsSpendsForTitle = FlatInSentencesSentence()
    private val inApprovalwordsStartWordsNote = FlatInSentencesSentence()
    private val inApprovalwordsStartWordsPrograms = FlatPairOfListNamed582InOrderAndListNamed582InOrder()
    private val inApprovalwordsStartWordsTitle = FlatInSentencesSentence()
    private val inApprovalwordsTextWordsLabel = FlatInSentencesSentence()
    private val inApprovalwordsTextWordsNotes = FlatInSentencesSentence()
    private val inApprovalwordsTextWordsStatus = FlatInSentencesSentence()
    private val inApprovalwordsTicksWordsPermissions = FlatInApprovalwordsPermissionWords()
    private val inApprovalwordsTicksWordsReason = FlatInSentencesSentence()
    private val inApprovalwordsTicksWordsTitle = FlatInSentencesSentence()
    private val inApprovalwordsVaultHoldWordsText = FlatInSentencesSentence()
    private val inApprovalwordsVaultWordsAskedName = FlatInSentencesSentence()
    private val inApprovalwordsVaultWordsGrants = FlatInSentencesSentence()
    private val inApprovalwordsVaultWordsLasts = FlatInSentencesSentence()
    private val pairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValueFirst = FlatInApprovalwordsSettingValue()
    private val pairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValueSecond = FlatInApprovalwordsSettingValue()
    private val pairOfInSentencesSentenceAndInSentencesSentenceFirst = FlatInSentencesSentence()
    private val pairOfInSentencesSentenceAndInSentencesSentenceSecond = FlatInSentencesSentence()
    private val pairOfInSentencesSentenceAndListNamed14InOrderFirst = FlatInSentencesSentence()
    private val pairOfInSentencesSentenceAndListNamed14InOrderSecond = FlatInSentencesSentence()
    private val pairOfListNamed582InOrderAndListNamed582InOrderFirst = FlatInApprovalwordsSettingValue()
    private val pairOfListNamed582InOrderAndListNamed582InOrderSecond = FlatInApprovalwordsSettingValue()

    fun inApprovalwordsCheckWords(from: FlatInApprovalwordsCheckWords): CheckWordsOfApprovalwords = CheckWordsOfApprovalwords(
        title = inApprovalwordsCheckTitle(from.title(inApprovalwordsCheckWordsTitle)),
        line = all.sentences.inSentencesSentence(from.line(inApprovalwordsCheckWordsLine)),
    )

    fun inApprovalwordsCheckTitle(from: FlatInApprovalwordsCheckTitle): CheckTitleOfApprovalwords = when (val variant = from.variant()) {
        FlatInApprovalwordsCheckTitleVariant.Card -> CheckTitleOfApprovalwords.Card(
            title = all.approval.inApprovalCardText(from.title(inApprovalwordsCheckTitleCardTitle)),
        )
        FlatInApprovalwordsCheckTitleVariant.App -> CheckTitleOfApprovalwords.App(
            sentence = all.sentences.inSentencesSentence(from.sentence(inApprovalwordsCheckTitleAppSentence)),
        )
        else -> throw BadBytes("CheckTitleOfApprovalwords $variant")
    }

    fun inApprovalwordsGlanceWords(from: FlatInApprovalwordsGlanceWords): GlanceWordsOfApprovalwords = GlanceWordsOfApprovalwords(
        card = from.card(inApprovalwordsGlanceWordsCard)?.let { all.bytes.approvalCard(it) },
        above = all.sentences.inSentencesSentence(from.above(inApprovalwordsGlanceWordsAbove)),
        line = inApprovalwordsHeadline(from.line(inApprovalwordsGlanceWordsLine)),
        place = all.sentences.inSentencesSentence(from.place(inApprovalwordsGlanceWordsPlace)),
        askedOn = from.askedOn(inApprovalwordsGlanceWordsAskedOn)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsHeadline(from: FlatInApprovalwordsHeadline): HeadlineOfApprovalwords = when (val variant = from.variant()) {
        FlatInApprovalwordsHeadlineVariant.Card -> HeadlineOfApprovalwords.Card(
            title = all.approval.inApprovalCardText(from.title(inApprovalwordsHeadlineCardTitle)),
        )
        FlatInApprovalwordsHeadlineVariant.App -> HeadlineOfApprovalwords.App(
            sentence = all.sentences.inSentencesSentence(from.sentence(inApprovalwordsHeadlineAppSentence)),
        )
        else -> throw BadBytes("HeadlineOfApprovalwords $variant")
    }

    fun inApprovalwordsShown(from: FlatInApprovalwordsShown): ShownOfApprovalwords = ShownOfApprovalwords(
        card = from.card(inApprovalwordsShownCard)?.let { all.bytes.approvalCard(it) },
        head = inApprovalwordsHead(from.head(inApprovalwordsShownHead)),
        state = from.state(inApprovalwordsShownState)?.let { inApprovalwordsHeading(it) },
        settled = from.settled(inApprovalwordsShownSettled)?.let { inApprovalwordsSettledWords(it) },
        line = from.line(inApprovalwordsShownLine)?.let { all.sentences.inSentencesSentence(it) },
        question = from.question(inApprovalwordsShownQuestion)?.let { inApprovalwordsHeading(it) },
        leftOut = inApprovalwordsLeftOut(from.leftOut(inApprovalwordsShownLeftOut)),
        end = from.end(inApprovalwordsShownEnd)?.let { all.sentences.inSentencesSentence(it) },
        continueUntil = from.continueUntil(inApprovalwordsShownContinueUntil)?.let { all.sentences.inSentencesSentence(it) },
        silence = from.silence(inApprovalwordsShownSilence)?.let { all.sentences.inSentencesSentence(it) },
        details = inApprovalwordsDetails(from.details(inApprovalwordsShownDetails)),
        media = from.media(inApprovalwordsShownMedia)?.let { inApprovalwordsMediaWords(it) },
        spendsFor = list(from.spendsForLength()) { inApprovalwordsSpendsFor(from.spendsFor(inApprovalwordsShownSpendsFor, it)) },
        lookalikes = from.lookalikes(inApprovalwordsShownLookalikes)?.let { all.sentences.inSentencesSentence(it) },
        field = from.field(inApprovalwordsShownField)?.let { inApprovalwordsFieldWords(it) },
        sections = list(from.sectionsLength()) { inApprovalwordsSectionWords(from.sections(inApprovalwordsShownSections, it)) },
        ticks = from.ticks(inApprovalwordsShownTicks)?.let { inApprovalwordsTicksWords(it) },
        toRead = from.toRead(inApprovalwordsShownToRead)?.let { inApprovalwordsTextWords(it) },
        programs = from.programs(inApprovalwordsShownPrograms)?.let { inApprovalwordsProgramWords(it) },
        options = list(from.optionsLength()) { inApprovalwordsOptionWords(from.options(inApprovalwordsShownOptions, it)) },
        folderChoice = from.folderChoice(inApprovalwordsShownFolderChoice)?.let { inApprovalwordsFolderWords(it) },
        onlyDecline = from.onlyDecline(inApprovalwordsShownOnlyDecline)?.let { all.sentences.inSentencesSentence(it) },
        danger = from.danger(inApprovalwordsShownDanger)?.let { inApprovalwordsHeading(it) },
        signed = from.signed(inApprovalwordsShownSigned)?.let { inApprovalwordsSignedWords(it) },
        keyNote = from.keyNote(inApprovalwordsShownKeyNote)?.let { inApprovalwordsNoteWords(it) },
        tryAgain = from.tryAgain(inApprovalwordsShownTryAgain)?.let { all.sentences.inSentencesSentence(it) },
        sendAgain = from.sendAgain(inApprovalwordsShownSendAgain)?.let { all.sentences.inSentencesSentence(it) },
        openPermissions = from.openPermissions(inApprovalwordsShownOpenPermissions)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsHead(from: FlatInApprovalwordsHead): HeadOfApprovalwords = HeadOfApprovalwords(
        title = all.sentences.inSentencesSentence(from.title(inApprovalwordsHeadTitle)),
        work = from.work(inApprovalwordsHeadWork)?.let { all.sentences.inSentencesSentence(it) },
        place = all.sentences.inSentencesSentence(from.place(inApprovalwordsHeadPlace)),
        askedOn = from.askedOn(inApprovalwordsHeadAskedOn)?.let { all.sentences.inSentencesSentence(it) },
        filedBy = from.filedBy(inApprovalwordsHeadFiledBy)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsHeading(from: FlatInApprovalwordsHeading): HeadingOfApprovalwords = HeadingOfApprovalwords(
        title = all.sentences.inSentencesSentence(from.title(inApprovalwordsHeadingTitle)),
        line = from.line(inApprovalwordsHeadingLine)?.let { all.sentences.inSentencesSentence(it) },
        spoken = from.spoken(inApprovalwordsHeadingSpoken)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsSettledWords(from: FlatInApprovalwordsSettledWords): SettledWordsOfApprovalwords = SettledWordsOfApprovalwords(
        at = from.at(inApprovalwordsSettledWordsAt)?.let { all.sentences.inSentencesSentence(it) },
        alwaysAllowed = from.alwaysAllowed(inApprovalwordsSettledWordsAlwaysAllowed)?.let { all.sentences.inSentencesSentence(it) },
        replaced = from.replaced(inApprovalwordsSettledWordsReplaced)?.let { all.sentences.inSentencesSentence(it) },
        openNewer = from.openNewer(inApprovalwordsSettledWordsOpenNewer)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsLeftOut(from: FlatInApprovalwordsLeftOut): LeftOutOfApprovalwords = LeftOutOfApprovalwords(
        heading = from.heading(inApprovalwordsLeftOutHeading)?.let { all.sentences.inSentencesSentence(it) },
        command = from.command(),
        paths = list(from.pathsLength()) { from.paths(it) },
        pattern = from.pattern(),
    )

    fun inApprovalwordsDetails(from: FlatInApprovalwordsDetails): DetailsOfApprovalwords = DetailsOfApprovalwords(
        inTheirWords = from.inTheirWords(inApprovalwordsDetailsInTheirWords)?.let { all.sentences.inSentencesSentence(it) },
        keepsRunning = from.keepsRunning(inApprovalwordsDetailsKeepsRunning)?.let { all.sentences.inSentencesSentence(it) },
        source = from.source(inApprovalwordsDetailsSource)?.let { all.sentences.inSentencesSentence(it) },
        trial = from.trial(inApprovalwordsDetailsTrial)?.let { all.sentences.inSentencesSentence(it) },
        signIn = from.signIn(inApprovalwordsDetailsSignIn)?.let { inApprovalwordsHeading(it) },
        comparison = from.comparison(inApprovalwordsDetailsComparison)?.let { inApprovalwordsComparisonWords(it) },
        capabilities = from.capabilities(inApprovalwordsDetailsCapabilities)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsComparisonWords(from: FlatInApprovalwordsComparisonWords): ComparisonWordsOfApprovalwords = ComparisonWordsOfApprovalwords(
        title = all.sentences.inSentencesSentence(from.title(inApprovalwordsComparisonWordsTitle)),
        rows = list(from.rowsLength()) { all.bytes.approvalSentenceSlot(from.rows(inApprovalwordsComparisonWordsRows, it)) },
        rest = all.sentences.inSentencesSentence(from.rest(inApprovalwordsComparisonWordsRest)),
    )

    fun inApprovalwordsMediaWords(from: FlatInApprovalwordsMediaWords): MediaWordsOfApprovalwords = MediaWordsOfApprovalwords(
        kind = all.sentences.inSentencesSentence(from.kind(inApprovalwordsMediaWordsKind)),
        model = inApprovalwordsLabelledWords(from.model(inApprovalwordsMediaWordsModel)),
        cost = inApprovalwordsLabelledWords(from.cost(inApprovalwordsMediaWordsCost)),
        project = from.project(inApprovalwordsMediaWordsProject)?.let { inApprovalwordsLabelledWords(it) },
        askedBy = inApprovalwordsLabelledWords(from.askedBy(inApprovalwordsMediaWordsAskedBy)),
        crossedTitle = from.crossedTitle(inApprovalwordsMediaWordsCrossedTitle)?.let { all.sentences.inSentencesSentence(it) },
        crossed = list(from.crossedLength()) { inApprovalwordsCrossedRow(from.crossed(inApprovalwordsMediaWordsCrossed, it)) },
        mayCostMore = from.mayCostMore(inApprovalwordsMediaWordsMayCostMore)?.let { all.sentences.inSentencesSentence(it) },
        onlyThisOne = from.onlyThisOne(inApprovalwordsMediaWordsOnlyThisOne)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsLabelledWords(from: FlatInApprovalwordsLabelledWords): LabelledWordsOfApprovalwords = LabelledWordsOfApprovalwords(
        label = all.sentences.inSentencesSentence(from.label(inApprovalwordsLabelledWordsLabel)),
        value = all.sentences.inSentencesSentence(from.value(inApprovalwordsLabelledWordsValue)),
    )

    fun inApprovalwordsCrossedRow(from: FlatInApprovalwordsCrossedRow): CrossedRowOfApprovalwords = CrossedRowOfApprovalwords(
        covers = inApprovalwordsCovers(from.covers(inApprovalwordsCrossedRowCovers)),
        title = all.sentences.inSentencesSentence(from.title(inApprovalwordsCrossedRowTitle)),
        amounts = all.sentences.inSentencesSentence(from.amounts(inApprovalwordsCrossedRowAmounts)),
    )

    fun inApprovalwordsCovers(from: FlatInApprovalwordsCovers): CoversOfApprovalwords = when (val variant = from.variant()) {
        FlatInApprovalwordsCoversVariant.Fonso -> CoversOfApprovalwords.Fonso(id = from.id())
        FlatInApprovalwordsCoversVariant.Project -> CoversOfApprovalwords.Project(id = from.id())
        FlatInApprovalwordsCoversVariant.Workspace -> CoversOfApprovalwords.Workspace(id = from.id())
        FlatInApprovalwordsCoversVariant.SignIn -> CoversOfApprovalwords.SignIn
        FlatInApprovalwordsCoversVariant.Everyone -> CoversOfApprovalwords.Everyone
        else -> throw BadBytes("CoversOfApprovalwords $variant")
    }

    fun inApprovalwordsSpendsFor(from: FlatInApprovalwordsSpendsFor): SpendsForOfApprovalwords = SpendsForOfApprovalwords(
        covers = inApprovalwordsCovers(from.covers(inApprovalwordsSpendsForCovers)),
        title = all.sentences.inSentencesSentence(from.title(inApprovalwordsSpendsForTitle)),
    )

    fun inApprovalwordsFieldWords(from: FlatInApprovalwordsFieldWords): FieldWordsOfApprovalwords = FieldWordsOfApprovalwords(
        hint = all.sentences.inSentencesSentence(from.hint(inApprovalwordsFieldWordsHint)),
        sealed = all.sentences.inSentencesSentence(from.sealed(inApprovalwordsFieldWordsSealed)),
        note = from.note(inApprovalwordsFieldWordsNote)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsSectionWords(from: FlatInApprovalwordsSectionWords): SectionWordsOfApprovalwords = SectionWordsOfApprovalwords(
        limit = all.sentences.inSentencesSentence(from.limit(inApprovalwordsSectionWordsLimit)),
        missing = from.missing(inApprovalwordsSectionWordsMissing)?.let { all.sentences.inSentencesSentence(it) },
        full = from.full(inApprovalwordsSectionWordsFull)?.let { all.sentences.inSentencesSentence(it) },
        rows = list(from.rowsLength()) { inApprovalwordsRowWords(from.rows(inApprovalwordsSectionWordsRows, it)) },
    )

    fun inApprovalwordsRowWords(from: FlatInApprovalwordsRowWords): RowWordsOfApprovalwords = RowWordsOfApprovalwords(
        staysOut = from.staysOut(inApprovalwordsRowWordsStaysOut)?.let { all.sentences.inSentencesSentence(it) },
        more = from.more(inApprovalwordsRowWordsMore)?.let { all.sentences.inSentencesSentence(it) },
        noLongerFollows = from.noLongerFollows(inApprovalwordsRowWordsNoLongerFollows)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsTicksWords(from: FlatInApprovalwordsTicksWords): TicksWordsOfApprovalwords = TicksWordsOfApprovalwords(
        title = from.title(inApprovalwordsTicksWordsTitle)?.let { all.sentences.inSentencesSentence(it) },
        reason = from.reason(inApprovalwordsTicksWordsReason)?.let { all.sentences.inSentencesSentence(it) },
        permissions = list(from.permissionsLength()) { inApprovalwordsPermissionWords(from.permissions(inApprovalwordsTicksWordsPermissions, it)) },
    )

    fun inApprovalwordsPermissionWords(from: FlatInApprovalwordsPermissionWords): PermissionWordsOfApprovalwords = PermissionWordsOfApprovalwords(
        computers = from.computers(inApprovalwordsPermissionWordsComputers)?.let { all.sentences.inSentencesSentence(it) },
        replaces = from.replaces(inApprovalwordsPermissionWordsReplaces)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsTextWords(from: FlatInApprovalwordsTextWords): TextWordsOfApprovalwords = TextWordsOfApprovalwords(
        label = all.sentences.inSentencesSentence(from.label(inApprovalwordsTextWordsLabel)),
        status = from.status(inApprovalwordsTextWordsStatus)?.let { all.sentences.inSentencesSentence(it) },
        notes = list(from.notesLength()) { all.sentences.inSentencesSentence(from.notes(inApprovalwordsTextWordsNotes, it)) },
    )

    fun inApprovalwordsProgramWords(from: FlatInApprovalwordsProgramWords): ProgramWordsOfApprovalwords = ProgramWordsOfApprovalwords(
        title = all.sentences.inSentencesSentence(from.title(inApprovalwordsProgramWordsTitle)),
        project = all.sentences.inSentencesSentence(from.project(inApprovalwordsProgramWordsProject)),
        programs = all.sentences.inSentencesSentence(from.programs(inApprovalwordsProgramWordsPrograms)),
        worktrees = from.worktrees(inApprovalwordsProgramWordsWorktrees)?.let { all.sentences.inSentencesSentence(it) },
        note = from.note(inApprovalwordsProgramWordsNote)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsOptionWords(from: FlatInApprovalwordsOptionWords): OptionWordsOfApprovalwords = OptionWordsOfApprovalwords(
        inFolderChoice = from.inFolderChoice(),
        title = from.title(inApprovalwordsOptionWordsTitle)?.let { all.sentences.inSentencesSentence(it) },
        hint = from.hint(inApprovalwordsOptionWordsHint)?.let { all.sentences.inSentencesSentence(it) },
        pale = from.pale(inApprovalwordsOptionWordsPale)?.let { all.sentences.inSentencesSentence(it) },
        thenATap = from.thenATap(inApprovalwordsOptionWordsThenATap)?.let { all.sentences.inSentencesSentence(it) },
        waits = from.waits(inApprovalwordsOptionWordsWaits)?.let { all.sentences.inSentencesSentence(it) },
        permission = from.permission(inApprovalwordsOptionWordsPermission)?.let { inApprovalwordsPermissionWords(it) },
    )

    fun inApprovalwordsFolderWords(from: FlatInApprovalwordsFolderWords): FolderWordsOfApprovalwords = FolderWordsOfApprovalwords(
        title = all.sentences.inSentencesSentence(from.title(inApprovalwordsFolderWordsTitle)),
        parts = list(from.partsLength()) { inApprovalwordsFolderPart(from.parts(inApprovalwordsFolderWordsParts, it)) },
        covers = all.sentences.inSentencesSentence(from.covers(inApprovalwordsFolderWordsCovers)),
        button = all.sentences.inSentencesSentence(from.button(inApprovalwordsFolderWordsButton)),
        option = from.option(),
    )

    fun inApprovalwordsFolderPart(from: FlatInApprovalwordsFolderPart): FolderPartOfApprovalwords = FolderPartOfApprovalwords(
        name = from.name(),
        folder = from.folder(),
        option = from.option(),
        isChosen = from.isChosen(),
        isOnPath = from.isOnPath(),
    )

    fun inApprovalwordsSignedWords(from: FlatInApprovalwordsSignedWords): SignedWordsOfApprovalwords = SignedWordsOfApprovalwords(
        question = inApprovalwordsHeading(from.question(inApprovalwordsSignedWordsQuestion)),
        askerNote = from.askerNote(inApprovalwordsSignedWordsAskerNote)?.let { all.sentences.inSentencesSentence(it) },
        requests = list(from.requestsLength()) { inApprovalwordsRequestWords(from.requests(inApprovalwordsSignedWordsRequests, it)) },
        lengths = list(from.lengthsLength()) { all.bytes.approvalSentenceSlot(from.lengths(inApprovalwordsSignedWordsLengths, it)) },
        lengthsTitle = from.lengthsTitle(inApprovalwordsSignedWordsLengthsTitle)?.let { all.sentences.inSentencesSentence(it) },
        reach = from.reach(inApprovalwordsSignedWordsReach)?.let { all.sentences.inSentencesSentence(it) },
        covers = list(from.coversLength()) { all.sentences.inSentencesSentence(from.covers(inApprovalwordsSignedWordsCovers, it)) },
        lastsLong = from.lastsLong(inApprovalwordsSignedWordsLastsLong)?.let { inApprovalwordsHeading(it) },
        yes = from.yes(inApprovalwordsSignedWordsYes)?.let { all.sentences.inSentencesSentence(it) },
        noYes = list(from.noYesLength()) { all.sentences.inSentencesSentence(from.noYes(inApprovalwordsSignedWordsNoYes, it)) },
        openSettings = from.openSettings(inApprovalwordsSignedWordsOpenSettings)?.let { all.sentences.inSentencesSentence(it) },
        permissions = list(from.permissionsLength()) { inApprovalwordsSignedPermission(from.permissions(inApprovalwordsSignedWordsPermissions, it)) },
        settings = from.settings(inApprovalwordsSignedWordsSettings)?.let { inApprovalwordsSettingsWords(it) },
        install = from.install(inApprovalwordsSignedWordsInstall)?.let { inApprovalwordsInstallWords(it) },
        vault = from.vault(inApprovalwordsSignedWordsVault)?.let { inApprovalwordsVaultWords(it) },
        transfer = from.transfer(inApprovalwordsSignedWordsTransfer)?.let { inApprovalwordsRecoveryTransferWords(it) },
    )

    fun inApprovalwordsRequestWords(from: FlatInApprovalwordsRequestWords): RequestWordsOfApprovalwords = RequestWordsOfApprovalwords(
        unreadable = from.unreadable(inApprovalwordsRequestWordsUnreadable)?.let { all.sentences.inSentencesSentence(it) },
        switch = from.switchIt(inApprovalwordsRequestWordsSwitchIt)?.let { all.sentences.inSentencesSentence(it) },
        destination = from.destination(inApprovalwordsRequestWordsDestination)?.let { inApprovalwordsDestinationWords(it) },
        undoable = from.undoable(inApprovalwordsRequestWordsUndoable)?.let { all.sentences.inSentencesSentence(it) },
        why = from.why(inApprovalwordsRequestWordsWhy)?.let { all.sentences.inSentencesSentence(it) },
        expects = from.expects(inApprovalwordsRequestWordsExpects)?.let { all.sentences.inSentencesSentence(it) },
        askedFrom = from.askedFrom(inApprovalwordsRequestWordsAskedFrom)?.let { all.sentences.inSentencesSentence(it) },
        signsIn = from.signsIn(inApprovalwordsRequestWordsSignsIn)?.let { all.sentences.inSentencesSentence(it) },
        program = from.program(inApprovalwordsRequestWordsProgram)?.let { inApprovalwordsRequestProgramWords(it) },
    )

    fun inApprovalwordsDestinationWords(from: FlatInApprovalwordsDestinationWords): DestinationWordsOfApprovalwords = DestinationWordsOfApprovalwords(
        title = all.sentences.inSentencesSentence(from.title(inApprovalwordsDestinationWordsTitle)),
        keyPlace = from.keyPlace(inApprovalwordsDestinationWordsKeyPlace)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsRequestProgramWords(from: FlatInApprovalwordsRequestProgramWords): RequestProgramWordsOfApprovalwords = RequestProgramWordsOfApprovalwords(
        path = all.sentences.inSentencesSentence(from.path(inApprovalwordsRequestProgramWordsPath)),
        file = all.sentences.inSentencesSentence(from.file(inApprovalwordsRequestProgramWordsFile)),
        arguments = all.sentences.inSentencesSentence(from.arguments(inApprovalwordsRequestProgramWordsArguments)),
        folder = all.sentences.inSentencesSentence(from.folder(inApprovalwordsRequestProgramWordsFolder)),
        computer = all.sentences.inSentencesSentence(from.computer(inApprovalwordsRequestProgramWordsComputer)),
        computerName = all.sentences.inSentencesSentence(from.computerName(inApprovalwordsRequestProgramWordsComputerName)),
    )

    fun inApprovalwordsSignedPermission(from: FlatInApprovalwordsSignedPermission): SignedPermissionOfApprovalwords = SignedPermissionOfApprovalwords(
        rows = list(from.rowsLength()) { inApprovalwordsPermissionRow(from.rows(inApprovalwordsSignedPermissionRows, it)) },
        computers = from.computers(inApprovalwordsSignedPermissionComputers)?.let { all.sentences.inSentencesSentence(it) },
        lasts = from.lasts(inApprovalwordsSignedPermissionLasts)?.let { all.sentences.inSentencesSentence(it) },
        replaces = from.replaces(inApprovalwordsSignedPermissionReplaces)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsPermissionRow(from: FlatInApprovalwordsPermissionRow): PermissionRowOfApprovalwords = PermissionRowOfApprovalwords(
        holder = all.sentences.inSentencesSentence(from.holder(inApprovalwordsPermissionRowHolder)),
        subject = all.sentences.inSentencesSentence(from.subject(inApprovalwordsPermissionRowSubject)),
        unnamed = from.unnamed(inApprovalwordsPermissionRowUnnamed)?.let { all.sentences.inSentencesSentence(it) },
        resource = from.resource(inApprovalwordsPermissionRowResource)?.let { all.sentences.inSentencesSentence(it) },
        effects = list(from.effectsLength()) { all.sentences.inSentencesSentence(from.effects(inApprovalwordsPermissionRowEffects, it)) },
        abilities = list(from.abilitiesLength()) { all.bytes.approvalSentenceSlot(from.abilities(inApprovalwordsPermissionRowAbilities, it)) },
        methods = from.methods(inApprovalwordsPermissionRowMethods)?.let { all.sentences.inSentencesSentence(it) },
        destination = from.destination(inApprovalwordsPermissionRowDestination)?.let { inApprovalwordsDestinationWords(it) },
        signsIn = from.signsIn(inApprovalwordsPermissionRowSignsIn)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsSettingsWords(from: FlatInApprovalwordsSettingsWords): SettingsWordsOfApprovalwords = SettingsWordsOfApprovalwords(
        beforeAndAfter = from.beforeAndAfter(inApprovalwordsSettingsWordsBeforeAndAfter)?.let { pairOfInSentencesSentenceAndInSentencesSentence(it) },
        changes = list(from.changesLength()) { inApprovalwordsChangeWords(from.changes(inApprovalwordsSettingsWordsChanges, it)) },
        exact = from.exact(inApprovalwordsSettingsWordsExact)?.let { all.sentences.inSentencesSentence(it) },
        safety = from.safety(inApprovalwordsSettingsWordsSafety)?.let { pairOfInSentencesSentenceAndInSentencesSentence(it) },
        replaces = from.replaces(inApprovalwordsSettingsWordsReplaces)?.let { all.sentences.inSentencesSentence(it) },
        policies = list(from.policiesLength()) { inApprovalwordsPolicyWords(from.policies(inApprovalwordsSettingsWordsPolicies, it)) },
        programsTitle = from.programsTitle(inApprovalwordsSettingsWordsProgramsTitle)?.let { all.sentences.inSentencesSentence(it) },
        starts = list(from.startsLength()) { inApprovalwordsStartWords(from.starts(inApprovalwordsSettingsWordsStarts, it)) },
        filesTitle = from.filesTitle(inApprovalwordsSettingsWordsFilesTitle)?.let { all.sentences.inSentencesSentence(it) },
        files = list(from.filesLength()) { pairOfInSentencesSentenceAndInSentencesSentence(from.files(inApprovalwordsSettingsWordsFiles, it)) },
        projectsTitle = from.projectsTitle(inApprovalwordsSettingsWordsProjectsTitle)?.let { all.sentences.inSentencesSentence(it) },
        effectsTitle = from.effectsTitle(inApprovalwordsSettingsWordsEffectsTitle)?.let { all.sentences.inSentencesSentence(it) },
        effects = list(from.effectsLength()) { all.sentences.inSentencesSentence(from.effects(inApprovalwordsSettingsWordsEffects, it)) },
        modules = list(from.modulesLength()) { pairOfInSentencesSentenceAndListNamed14InOrder(from.modules(inApprovalwordsSettingsWordsModules, it)) },
        rollback = list(from.rollbackLength()) { inApprovalwordsRollbackWords(from.rollback(inApprovalwordsSettingsWordsRollback, it)) },
        notShown = from.notShown(inApprovalwordsSettingsWordsNotShown)?.let { all.sentences.inSentencesSentence(it) },
        noNote = from.noNote(inApprovalwordsSettingsWordsNoNote)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsChangeWords(from: FlatInApprovalwordsChangeWords): ChangeWordsOfApprovalwords = ChangeWordsOfApprovalwords(
        module = from.module(inApprovalwordsChangeWordsModule)?.let { all.sentences.inSentencesSentence(it) },
        title = from.title(inApprovalwordsChangeWordsTitle)?.let { all.sentences.inSentencesSentence(it) },
        from = from.from(inApprovalwordsChangeWordsFrom)?.let { all.sentences.inSentencesSentence(it) },
        to = from.to(inApprovalwordsChangeWordsTo)?.let { all.sentences.inSentencesSentence(it) },
        values = from.values(inApprovalwordsChangeWordsValues)?.let { pairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue(it) },
        sources = from.sources(inApprovalwordsChangeWordsSources)?.let { pairOfInSentencesSentenceAndInSentencesSentence(it) },
        applies = from.applies(inApprovalwordsChangeWordsApplies)?.let { all.sentences.inSentencesSentence(it) },
        loosens = from.loosens(inApprovalwordsChangeWordsLoosens)?.let { all.sentences.inSentencesSentence(it) },
        changedBy = from.changedBy(inApprovalwordsChangeWordsChangedBy)?.let { inApprovalwordsChangedByWords(it) },
    )

    fun inApprovalwordsSettingValue(from: FlatInApprovalwordsSettingValue): SettingValueOfApprovalwords = when (val variant = from.variant()) {
        FlatInApprovalwordsSettingValueVariant.App -> SettingValueOfApprovalwords.App(
            sentence = all.sentences.inSentencesSentence(from.sentence(inApprovalwordsSettingValueAppSentence)),
        )
        FlatInApprovalwordsSettingValueVariant.Own -> SettingValueOfApprovalwords.Own(text = from.text())
        else -> throw BadBytes("SettingValueOfApprovalwords $variant")
    }

    fun inApprovalwordsChangedByWords(from: FlatInApprovalwordsChangedByWords): ChangedByWordsOfApprovalwords = ChangedByWordsOfApprovalwords(
        authors = list(from.authorsLength()) { inApprovalwordsAuthorWords(from.authors(inApprovalwordsChangedByWordsAuthors, it)) },
        others = from.others(inApprovalwordsChangedByWordsOthers)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsAuthorWords(from: FlatInApprovalwordsAuthorWords): AuthorWordsOfApprovalwords = AuthorWordsOfApprovalwords(
        line = all.sentences.inSentencesSentence(from.line(inApprovalwordsAuthorWordsLine)),
        wrote = from.wrote(inApprovalwordsAuthorWordsWrote)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsPolicyWords(from: FlatInApprovalwordsPolicyWords): PolicyWordsOfApprovalwords = PolicyWordsOfApprovalwords(
        title = all.sentences.inSentencesSentence(from.title(inApprovalwordsPolicyWordsTitle)),
        note = from.note(inApprovalwordsPolicyWordsNote)?.let { all.sentences.inSentencesSentence(it) },
        entries = list(from.entriesLength()) { inApprovalwordsEntryWords(from.entries(inApprovalwordsPolicyWordsEntries, it)) },
        programs = from.programs(inApprovalwordsPolicyWordsPrograms)?.let { pairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue(it) },
    )

    fun inApprovalwordsEntryWords(from: FlatInApprovalwordsEntryWords): EntryWordsOfApprovalwords = EntryWordsOfApprovalwords(
        title = from.title(inApprovalwordsEntryWordsTitle)?.let { all.sentences.inSentencesSentence(it) },
        before = from.before(inApprovalwordsEntryWordsBefore)?.let { inApprovalwordsSettingValue(it) },
        after = from.after(inApprovalwordsEntryWordsAfter)?.let { inApprovalwordsSettingValue(it) },
    )

    fun inApprovalwordsStartWords(from: FlatInApprovalwordsStartWords): StartWordsOfApprovalwords = StartWordsOfApprovalwords(
        title = all.sentences.inSentencesSentence(from.title(inApprovalwordsStartWordsTitle)),
        note = from.note(inApprovalwordsStartWordsNote)?.let { all.sentences.inSentencesSentence(it) },
        programs = list(from.programsLength()) { pairOfListNamed582InOrderAndListNamed582InOrder(from.programs(inApprovalwordsStartWordsPrograms, it)) },
    )

    fun inApprovalwordsRollbackWords(from: FlatInApprovalwordsRollbackWords): RollbackWordsOfApprovalwords = RollbackWordsOfApprovalwords(
        title = all.sentences.inSentencesSentence(from.title(inApprovalwordsRollbackWordsTitle)),
        approvedThen = inApprovalwordsSettingValue(from.approvedThen(inApprovalwordsRollbackWordsApprovedThen)),
        onDiskNow = inApprovalwordsSettingValue(from.onDiskNow(inApprovalwordsRollbackWordsOnDiskNow)),
    )

    fun inApprovalwordsInstallWords(from: FlatInApprovalwordsInstallWords): InstallWordsOfApprovalwords = InstallWordsOfApprovalwords(
        runsOn = all.sentences.inSentencesSentence(from.runsOn(inApprovalwordsInstallWordsRunsOn)),
        version = all.sentences.inSentencesSentence(from.version(inApprovalwordsInstallWordsVersion)),
        allows = from.allows(inApprovalwordsInstallWordsAllows)?.let { all.sentences.inSentencesSentence(it) },
        requests = list(from.requestsLength()) { inApprovalwordsInstallRequestWords(from.requests(inApprovalwordsInstallWordsRequests, it)) },
        saysItself = from.saysItself(inApprovalwordsInstallWordsSaysItself)?.let { all.sentences.inSentencesSentence(it) },
        source = from.source(inApprovalwordsInstallWordsSource)?.let { all.sentences.inSentencesSentence(it) },
        trial = from.trial(inApprovalwordsInstallWordsTrial)?.let { all.sentences.inSentencesSentence(it) },
        comparison = from.comparison(inApprovalwordsInstallWordsComparison)?.let { inApprovalwordsComparisonWords(it) },
        capabilities = from.capabilities(inApprovalwordsInstallWordsCapabilities)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsInstallRequestWords(from: FlatInApprovalwordsInstallRequestWords): InstallRequestWordsOfApprovalwords = InstallRequestWordsOfApprovalwords(
        subject = all.sentences.inSentencesSentence(from.subject(inApprovalwordsInstallRequestWordsSubject)),
        destination = inApprovalwordsDestinationWords(from.destination(inApprovalwordsInstallRequestWordsDestination)),
        methods = from.methods(inApprovalwordsInstallRequestWordsMethods)?.let { all.sentences.inSentencesSentence(it) },
        lasts = all.sentences.inSentencesSentence(from.lasts(inApprovalwordsInstallRequestWordsLasts)),
    )

    fun inApprovalwordsVaultWords(from: FlatInApprovalwordsVaultWords): VaultWordsOfApprovalwords = VaultWordsOfApprovalwords(
        grants = list(from.grantsLength()) { all.sentences.inSentencesSentence(from.grants(inApprovalwordsVaultWordsGrants, it)) },
        askedName = from.askedName(inApprovalwordsVaultWordsAskedName)?.let { all.sentences.inSentencesSentence(it) },
        lasts = all.sentences.inSentencesSentence(from.lasts(inApprovalwordsVaultWordsLasts)),
    )

    fun inApprovalwordsRecoveryTransferWords(from: FlatInApprovalwordsRecoveryTransferWords): RecoveryTransferWordsOfApprovalwords = RecoveryTransferWordsOfApprovalwords(
        title = all.sentences.inSentencesSentence(from.title(inApprovalwordsRecoveryTransferWordsTitle)),
        rows = list(from.rowsLength()) { inApprovalwordsHeading(from.rows(inApprovalwordsRecoveryTransferWordsRows, it)) },
    )

    fun inApprovalwordsNoteWords(from: FlatInApprovalwordsNoteWords): NoteWordsOfApprovalwords = NoteWordsOfApprovalwords(
        note = inApprovalwordsHeading(from.note(inApprovalwordsNoteWordsNote)),
        openComputer = from.openComputer(inApprovalwordsNoteWordsOpenComputer)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsVaultHoldWords(from: FlatInApprovalwordsVaultHoldWords): VaultHoldWordsOfApprovalwords = VaultHoldWordsOfApprovalwords(
        text = all.sentences.inSentencesSentence(from.text(inApprovalwordsVaultHoldWordsText)),
        command = from.command(),
    )

    fun inApprovalwordsAskAgainWords(from: FlatInApprovalwordsAskAgainWords): AskAgainWordsOfApprovalwords = AskAgainWordsOfApprovalwords(
        note = inApprovalwordsHeading(from.note(inApprovalwordsAskAgainWordsNote)),
        askAgain = all.sentences.inSentencesSentence(from.askAgain(inApprovalwordsAskAgainWordsAskAgain)),
        failed = from.failed(inApprovalwordsAskAgainWordsFailed)?.let { all.sentences.inSentencesSentence(it) },
    )

    fun inApprovalwordsDevice(number: Int): DeviceOfApprovalwords = DeviceOfApprovalwords.entries[number]

    private fun pairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue(from: FlatPairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue) = Pair(inApprovalwordsSettingValue(from.first(pairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValueFirst)), inApprovalwordsSettingValue(from.second(pairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValueSecond)))

    private fun pairOfInSentencesSentenceAndInSentencesSentence(from: FlatPairOfInSentencesSentenceAndInSentencesSentence) = Pair(all.sentences.inSentencesSentence(from.first(pairOfInSentencesSentenceAndInSentencesSentenceFirst)), all.sentences.inSentencesSentence(from.second(pairOfInSentencesSentenceAndInSentencesSentenceSecond)))

    private fun pairOfInSentencesSentenceAndListNamed14InOrder(from: FlatPairOfInSentencesSentenceAndListNamed14InOrder) = Pair(all.sentences.inSentencesSentence(from.first(pairOfInSentencesSentenceAndListNamed14InOrderFirst)), list(from.secondLength()) { all.sentences.inSentencesSentence(from.second(pairOfInSentencesSentenceAndListNamed14InOrderSecond, it)) })

    private fun pairOfListNamed582InOrderAndListNamed582InOrder(from: FlatPairOfListNamed582InOrderAndListNamed582InOrder) = Pair(list(from.firstLength()) { inApprovalwordsSettingValue(from.first(pairOfListNamed582InOrderAndListNamed582InOrderFirst, it)) }, list(from.secondLength()) { inApprovalwordsSettingValue(from.second(pairOfListNamed582InOrderAndListNamed582InOrderSecond, it)) })
}
