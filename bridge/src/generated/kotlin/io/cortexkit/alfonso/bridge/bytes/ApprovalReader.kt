// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.approval.At as AtOfApproval
import io.cortexkit.alfonso.bridge.approval.AtVault as AtVaultOfApproval
import io.cortexkit.alfonso.bridge.approval.Author as AuthorOfApproval
import io.cortexkit.alfonso.bridge.approval.By as ByOfApproval
import io.cortexkit.alfonso.bridge.approval.CardText as CardTextOfApproval
import io.cortexkit.alfonso.bridge.approval.Change as ChangeOfApproval
import io.cortexkit.alfonso.bridge.approval.ChangeRow as ChangeRowOfApproval
import io.cortexkit.alfonso.bridge.approval.ChangeWords as ChangeWordsOfApproval
import io.cortexkit.alfonso.bridge.approval.ChangedBy as ChangedByOfApproval
import io.cortexkit.alfonso.bridge.approval.Check as CheckOfApproval
import io.cortexkit.alfonso.bridge.approval.CheckAbout as CheckAboutOfApproval
import io.cortexkit.alfonso.bridge.approval.ChoicesVersion as ChoicesVersionOfApproval
import io.cortexkit.alfonso.bridge.approval.Choosing as ChoosingOfApproval
import io.cortexkit.alfonso.bridge.approval.Command as CommandOfApproval
import io.cortexkit.alfonso.bridge.approval.CommandParts as CommandPartsOfApproval
import io.cortexkit.alfonso.bridge.approval.Comparison as ComparisonOfApproval
import io.cortexkit.alfonso.bridge.approval.Difference as DifferenceOfApproval
import io.cortexkit.alfonso.bridge.approval.DryRun as DryRunOfApproval
import io.cortexkit.alfonso.bridge.approval.End as EndOfApproval
import io.cortexkit.alfonso.bridge.approval.Ending as EndingOfApproval
import io.cortexkit.alfonso.bridge.approval.Fact as FactOfApproval
import io.cortexkit.alfonso.bridge.approval.Field as FieldOfApproval
import io.cortexkit.alfonso.bridge.approval.FieldState as FieldStateOfApproval
import io.cortexkit.alfonso.bridge.approval.FolderChoice as FolderChoiceOfApproval
import io.cortexkit.alfonso.bridge.approval.Fonso as FonsoOfApproval
import io.cortexkit.alfonso.bridge.approval.ForGood as ForGoodOfApproval
import io.cortexkit.alfonso.bridge.approval.GlanceAsker as GlanceAskerOfApproval
import io.cortexkit.alfonso.bridge.approval.GlanceLine as GlanceLineOfApproval
import io.cortexkit.alfonso.bridge.approval.Gone as GoneOfApproval
import io.cortexkit.alfonso.bridge.approval.Kind as KindOfApproval
import io.cortexkit.alfonso.bridge.approval.Labeled as LabeledOfApproval
import io.cortexkit.alfonso.bridge.approval.LeftOut as LeftOutOfApproval
import io.cortexkit.alfonso.bridge.approval.Line as LineOfApproval
import io.cortexkit.alfonso.bridge.approval.Media as MediaOfApproval
import io.cortexkit.alfonso.bridge.approval.MediaKind as MediaKindOfApproval
import io.cortexkit.alfonso.bridge.approval.MediaLimit as MediaLimitOfApproval
import io.cortexkit.alfonso.bridge.approval.MediaReason as MediaReasonOfApproval
import io.cortexkit.alfonso.bridge.approval.MediaRule as MediaRuleOfApproval
import io.cortexkit.alfonso.bridge.approval.NoCheck as NoCheckOfApproval
import io.cortexkit.alfonso.bridge.approval.NoDoes as NoDoesOfApproval
import io.cortexkit.alfonso.bridge.approval.NoYes as NoYesOfApproval
import io.cortexkit.alfonso.bridge.approval.NotHere as NotHereOfApproval
import io.cortexkit.alfonso.bridge.approval.Offer as OfferOfApproval
import io.cortexkit.alfonso.bridge.approval.OnlyDecline as OnlyDeclineOfApproval
import io.cortexkit.alfonso.bridge.approval.OpenedText as OpenedTextOfApproval
import io.cortexkit.alfonso.bridge.approval.Outcome as OutcomeOfApproval
import io.cortexkit.alfonso.bridge.approval.Page as PageOfApproval
import io.cortexkit.alfonso.bridge.approval.Pale as PaleOfApproval
import io.cortexkit.alfonso.bridge.approval.Paragraph as ParagraphOfApproval
import io.cortexkit.alfonso.bridge.approval.Part as PartOfApproval
import io.cortexkit.alfonso.bridge.approval.PathStep as PathStepOfApproval
import io.cortexkit.alfonso.bridge.approval.Place as PlaceOfApproval
import io.cortexkit.alfonso.bridge.approval.Programs as ProgramsOfApproval
import io.cortexkit.alfonso.bridge.approval.ProgramsAre as ProgramsAreOfApproval
import io.cortexkit.alfonso.bridge.approval.Rows as RowsOfApproval
import io.cortexkit.alfonso.bridge.approval.RowsId as RowsIdOfApproval
import io.cortexkit.alfonso.bridge.approval.SaysItself as SaysItselfOfApproval
import io.cortexkit.alfonso.bridge.approval.SecretGlance as SecretGlanceOfApproval
import io.cortexkit.alfonso.bridge.approval.Section as SectionOfApproval
import io.cortexkit.alfonso.bridge.approval.Settled as SettledOfApproval
import io.cortexkit.alfonso.bridge.approval.Signed as SignedOfApproval
import io.cortexkit.alfonso.bridge.approval.SignedLine as SignedLineOfApproval
import io.cortexkit.alfonso.bridge.approval.Signs as SignsOfApproval
import io.cortexkit.alfonso.bridge.approval.Silence as SilenceOfApproval
import io.cortexkit.alfonso.bridge.approval.Source as SourceOfApproval
import io.cortexkit.alfonso.bridge.approval.SpendingFor as SpendingForOfApproval
import io.cortexkit.alfonso.bridge.approval.State as StateOfApproval
import io.cortexkit.alfonso.bridge.approval.StaysOff as StaysOffOfApproval
import io.cortexkit.alfonso.bridge.approval.Switch as SwitchOfApproval
import io.cortexkit.alfonso.bridge.approval.Target as TargetOfApproval
import io.cortexkit.alfonso.bridge.approval.TextId as TextIdOfApproval
import io.cortexkit.alfonso.bridge.approval.TextIs as TextIsOfApproval
import io.cortexkit.alfonso.bridge.approval.Thing as ThingOfApproval
import io.cortexkit.alfonso.bridge.approval.Ticked as TickedOfApproval
import io.cortexkit.alfonso.bridge.approval.TicksAllow as TicksAllowOfApproval
import io.cortexkit.alfonso.bridge.approval.ToRead as ToReadOfApproval
import io.cortexkit.alfonso.bridge.approval.Tool as ToolOfApproval
import io.cortexkit.alfonso.bridge.approval.VaultPlace as VaultPlaceOfApproval
import io.cortexkit.alfonso.bridge.approval.Version as VersionOfApproval
import io.cortexkit.alfonso.bridge.approval.What as WhatOfApproval
import io.cortexkit.alfonso.bridge.approval.Who as WhoOfApproval
import io.cortexkit.alfonso.bridge.approval.Without as WithoutOfApproval
import io.cortexkit.alfonso.bridge.approval.Worktrees as WorktreesOfApproval
import io.cortexkit.alfonso.bridge.approval.Yes as YesOfApproval
import io.cortexkit.alfonso.bridge.flat.InApprovalAt as FlatInApprovalAt
import io.cortexkit.alfonso.bridge.flat.InApprovalAtVariant as FlatInApprovalAtVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalAuthor as FlatInApprovalAuthor
import io.cortexkit.alfonso.bridge.flat.InApprovalCardText as FlatInApprovalCardText
import io.cortexkit.alfonso.bridge.flat.InApprovalChange as FlatInApprovalChange
import io.cortexkit.alfonso.bridge.flat.InApprovalChangeRow as FlatInApprovalChangeRow
import io.cortexkit.alfonso.bridge.flat.InApprovalChangeVariant as FlatInApprovalChangeVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalChangeWords as FlatInApprovalChangeWords
import io.cortexkit.alfonso.bridge.flat.InApprovalChangedBy as FlatInApprovalChangedBy
import io.cortexkit.alfonso.bridge.flat.InApprovalCheck as FlatInApprovalCheck
import io.cortexkit.alfonso.bridge.flat.InApprovalCheckAbout as FlatInApprovalCheckAbout
import io.cortexkit.alfonso.bridge.flat.InApprovalCheckAboutVariant as FlatInApprovalCheckAboutVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalChoosing as FlatInApprovalChoosing
import io.cortexkit.alfonso.bridge.flat.InApprovalCommand as FlatInApprovalCommand
import io.cortexkit.alfonso.bridge.flat.InApprovalCommandParts as FlatInApprovalCommandParts
import io.cortexkit.alfonso.bridge.flat.InApprovalComparison as FlatInApprovalComparison
import io.cortexkit.alfonso.bridge.flat.InApprovalDifference as FlatInApprovalDifference
import io.cortexkit.alfonso.bridge.flat.InApprovalDryRun as FlatInApprovalDryRun
import io.cortexkit.alfonso.bridge.flat.InApprovalEnd as FlatInApprovalEnd
import io.cortexkit.alfonso.bridge.flat.InApprovalEndVariant as FlatInApprovalEndVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalEnding as FlatInApprovalEnding
import io.cortexkit.alfonso.bridge.flat.InApprovalEndingVariant as FlatInApprovalEndingVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalFact as FlatInApprovalFact
import io.cortexkit.alfonso.bridge.flat.InApprovalField as FlatInApprovalField
import io.cortexkit.alfonso.bridge.flat.InApprovalFolderChoice as FlatInApprovalFolderChoice
import io.cortexkit.alfonso.bridge.flat.InApprovalFonso as FlatInApprovalFonso
import io.cortexkit.alfonso.bridge.flat.InApprovalForGood as FlatInApprovalForGood
import io.cortexkit.alfonso.bridge.flat.InApprovalGlanceAsker as FlatInApprovalGlanceAsker
import io.cortexkit.alfonso.bridge.flat.InApprovalGlanceAskerVariant as FlatInApprovalGlanceAskerVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalGlanceLine as FlatInApprovalGlanceLine
import io.cortexkit.alfonso.bridge.flat.InApprovalGlanceLineVariant as FlatInApprovalGlanceLineVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalKind as FlatInApprovalKind
import io.cortexkit.alfonso.bridge.flat.InApprovalKindVariant as FlatInApprovalKindVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalLabeled as FlatInApprovalLabeled
import io.cortexkit.alfonso.bridge.flat.InApprovalLeftOut as FlatInApprovalLeftOut
import io.cortexkit.alfonso.bridge.flat.InApprovalLine as FlatInApprovalLine
import io.cortexkit.alfonso.bridge.flat.InApprovalLineVariant as FlatInApprovalLineVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalMedia as FlatInApprovalMedia
import io.cortexkit.alfonso.bridge.flat.InApprovalMediaLimit as FlatInApprovalMediaLimit
import io.cortexkit.alfonso.bridge.flat.InApprovalMediaRule as FlatInApprovalMediaRule
import io.cortexkit.alfonso.bridge.flat.InApprovalNoYes as FlatInApprovalNoYes
import io.cortexkit.alfonso.bridge.flat.InApprovalNoYesVariant as FlatInApprovalNoYesVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalNotHere as FlatInApprovalNotHere
import io.cortexkit.alfonso.bridge.flat.InApprovalNotHereVariant as FlatInApprovalNotHereVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalOffer as FlatInApprovalOffer
import io.cortexkit.alfonso.bridge.flat.InApprovalOpenedText as FlatInApprovalOpenedText
import io.cortexkit.alfonso.bridge.flat.InApprovalOutcome as FlatInApprovalOutcome
import io.cortexkit.alfonso.bridge.flat.InApprovalOutcomeVariant as FlatInApprovalOutcomeVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalPage as FlatInApprovalPage
import io.cortexkit.alfonso.bridge.flat.InApprovalPale as FlatInApprovalPale
import io.cortexkit.alfonso.bridge.flat.InApprovalPaleVariant as FlatInApprovalPaleVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalParagraph as FlatInApprovalParagraph
import io.cortexkit.alfonso.bridge.flat.InApprovalPart as FlatInApprovalPart
import io.cortexkit.alfonso.bridge.flat.InApprovalPartVariant as FlatInApprovalPartVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalPathStep as FlatInApprovalPathStep
import io.cortexkit.alfonso.bridge.flat.InApprovalPlace as FlatInApprovalPlace
import io.cortexkit.alfonso.bridge.flat.InApprovalPlaceVariant as FlatInApprovalPlaceVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalPrograms as FlatInApprovalPrograms
import io.cortexkit.alfonso.bridge.flat.InApprovalRows as FlatInApprovalRows
import io.cortexkit.alfonso.bridge.flat.InApprovalSaysItself as FlatInApprovalSaysItself
import io.cortexkit.alfonso.bridge.flat.InApprovalSecretGlance as FlatInApprovalSecretGlance
import io.cortexkit.alfonso.bridge.flat.InApprovalSecretGlanceVariant as FlatInApprovalSecretGlanceVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalSection as FlatInApprovalSection
import io.cortexkit.alfonso.bridge.flat.InApprovalSettled as FlatInApprovalSettled
import io.cortexkit.alfonso.bridge.flat.InApprovalSigned as FlatInApprovalSigned
import io.cortexkit.alfonso.bridge.flat.InApprovalSignedLine as FlatInApprovalSignedLine
import io.cortexkit.alfonso.bridge.flat.InApprovalSignedLineVariant as FlatInApprovalSignedLineVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalSigns as FlatInApprovalSigns
import io.cortexkit.alfonso.bridge.flat.InApprovalSilence as FlatInApprovalSilence
import io.cortexkit.alfonso.bridge.flat.InApprovalSilenceVariant as FlatInApprovalSilenceVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalSource as FlatInApprovalSource
import io.cortexkit.alfonso.bridge.flat.InApprovalSpendingFor as FlatInApprovalSpendingFor
import io.cortexkit.alfonso.bridge.flat.InApprovalState as FlatInApprovalState
import io.cortexkit.alfonso.bridge.flat.InApprovalStateVariant as FlatInApprovalStateVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalStaysOff as FlatInApprovalStaysOff
import io.cortexkit.alfonso.bridge.flat.InApprovalStaysOffVariant as FlatInApprovalStaysOffVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalSwitch as FlatInApprovalSwitch
import io.cortexkit.alfonso.bridge.flat.InApprovalTarget as FlatInApprovalTarget
import io.cortexkit.alfonso.bridge.flat.InApprovalTextIs as FlatInApprovalTextIs
import io.cortexkit.alfonso.bridge.flat.InApprovalTextIsVariant as FlatInApprovalTextIsVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalThing as FlatInApprovalThing
import io.cortexkit.alfonso.bridge.flat.InApprovalTicked as FlatInApprovalTicked
import io.cortexkit.alfonso.bridge.flat.InApprovalTicksAllow as FlatInApprovalTicksAllow
import io.cortexkit.alfonso.bridge.flat.InApprovalTicksAllowVariant as FlatInApprovalTicksAllowVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalToRead as FlatInApprovalToRead
import io.cortexkit.alfonso.bridge.flat.InApprovalTool as FlatInApprovalTool
import io.cortexkit.alfonso.bridge.flat.InApprovalVaultPlace as FlatInApprovalVaultPlace
import io.cortexkit.alfonso.bridge.flat.InApprovalWhat as FlatInApprovalWhat
import io.cortexkit.alfonso.bridge.flat.InApprovalWho as FlatInApprovalWho
import io.cortexkit.alfonso.bridge.flat.InApprovalWhoVariant as FlatInApprovalWhoVariant
import io.cortexkit.alfonso.bridge.flat.InApprovalWorktrees as FlatInApprovalWorktrees
import io.cortexkit.alfonso.bridge.flat.InApprovalYes as FlatInApprovalYes
import io.cortexkit.alfonso.bridge.flat.InCardwordsChoice as FlatInCardwordsChoice
import io.cortexkit.alfonso.bridge.flat.InSignedChoice as FlatInSignedChoice
import io.cortexkit.alfonso.bridge.flat.InSignedFacts as FlatInSignedFacts
import io.cortexkit.alfonso.bridge.flat.InSignedLasts as FlatInSignedLasts
import io.cortexkit.alfonso.bridge.flat.InSignedNamed as FlatInSignedNamed
import io.cortexkit.alfonso.bridge.flat.InSignedOnlyNo as FlatInSignedOnlyNo
import io.cortexkit.alfonso.bridge.flat.InSignedPart as FlatInSignedPart
import io.cortexkit.alfonso.bridge.flat.InSignedPermission as FlatInSignedPermission
import io.cortexkit.alfonso.bridge.flat.InSignedPermissionLine as FlatInSignedPermissionLine
import io.cortexkit.alfonso.bridge.flat.InSignedTiming as FlatInSignedTiming
import io.cortexkit.alfonso.bridge.flat.InSignedTransferNames as FlatInSignedTransferNames
import io.cortexkit.alfonso.bridge.flat.InSignedWho as FlatInSignedWho
import io.cortexkit.alfonso.bridge.flat.VaultCode as FlatVaultCode

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ApprovalReader(private val all: DownReader) {
    private val inApprovalAuthorWho = FlatInApprovalWho()
    private val inApprovalAuthorWrote = FlatInApprovalCardText()
    private val inApprovalCardTextAt = FlatInApprovalAt()
    private val inApprovalChangeAddedText = FlatInApprovalCardText()
    private val inApprovalChangeChangedAfter = FlatInApprovalCardText()
    private val inApprovalChangeChangedBefore = FlatInApprovalCardText()
    private val inApprovalChangeOtherList = FlatInApprovalCardText()
    private val inApprovalChangeRemovedText = FlatInApprovalCardText()
    private val inApprovalChangeRowChangedBy = FlatInApprovalChangedBy()
    private val inApprovalChangeRowWords = FlatInApprovalChangeWords()
    private val inApprovalChangeWordsFrom = FlatInApprovalPart()
    private val inApprovalChangeWordsModule = FlatInApprovalPart()
    private val inApprovalChangeWordsTitle = FlatInApprovalPart()
    private val inApprovalChangeWordsTo = FlatInApprovalPart()
    private val inApprovalChangedByAuthors = FlatInApprovalAuthor()
    private val inApprovalCheckAbout = FlatInApprovalCheckAbout()
    private val inApprovalCheckOption = FlatInApprovalCardText()
    private val inApprovalCheckPlace = FlatInApprovalPlace()
    private val inApprovalCheckQuestion = FlatInApprovalCardText()
    private val inApprovalCheckWho = FlatInApprovalWho()
    private val inApprovalChoosingRows = FlatInApprovalTicked()
    private val inApprovalChoosingSection = FlatInApprovalSection()
    private val inApprovalCommandFolder = FlatInApprovalCardText()
    private val inApprovalCommandMarked = FlatInApprovalCommandParts()
    private val inApprovalCommandNote = FlatInApprovalCardText()
    private val inApprovalCommandPartsFolder = FlatInApprovalParagraph()
    private val inApprovalCommandPartsLines = FlatInApprovalParagraph()
    private val inApprovalCommandPartsShell = FlatInApprovalParagraph()
    private val inApprovalCommandReason = FlatInApprovalCardText()
    private val inApprovalCommandShell = FlatInApprovalCardText()
    private val inApprovalCommandText = FlatInApprovalCardText()
    private val inApprovalComparisonAgainst = FlatInApprovalCardText()
    private val inApprovalComparisonNote = FlatInApprovalCardText()
    private val inApprovalComparisonRows = FlatInApprovalDifference()
    private val inApprovalDifferenceChange = FlatInApprovalChange()
    private val inApprovalDifferenceLabel = FlatInApprovalCardText()
    private val inApprovalDryRunProblems = FlatInApprovalCardText()
    private val inApprovalDryRunSummary = FlatInApprovalCardText()
    private val inApprovalDryRunWould = FlatInApprovalCardText()
    private val inApprovalEndingAllowedText = FlatInApprovalCardText()
    private val inApprovalEndingDeclinedText = FlatInApprovalCardText()
    private val inApprovalEndingUnclearText = FlatInApprovalCardText()
    private val inApprovalFactLabel = FlatInApprovalCardText()
    private val inApprovalFactValue = FlatInApprovalCardText()
    private val inApprovalFieldLabel = FlatInApprovalCardText()
    private val inApprovalFieldRequester = FlatInApprovalCardText()
    private val inApprovalFolderChoiceChosen = FlatInCardwordsChoice()
    private val inApprovalFolderChoiceOffered = FlatInCardwordsChoice()
    private val inApprovalForGoodLasts = FlatInSignedLasts()
    private val inApprovalForGoodLines = FlatInSignedPermissionLine()
    private val inApprovalForGoodPermission = FlatInSignedPermission()
    private val inApprovalGlanceAskerPersonPerson = FlatInApprovalWho()
    private val inApprovalGlanceLineMediaOutput = FlatInApprovalCardText()
    private val inApprovalGlanceLineQuestionQuestion = FlatInApprovalCardText()
    private val inApprovalGlanceLineRecoveryTransferTransferNames = FlatInSignedTransferNames()
    private val inApprovalGlanceLineSecretSecret = FlatInApprovalSecretGlance()
    private val inApprovalGlanceLineVaultAccessWho = FlatInSignedWho()
    private val inApprovalLabeledLabel = FlatInApprovalCardText()
    private val inApprovalLabeledText = FlatInApprovalCardText()
    private val inApprovalLeftOutCode = FlatVaultCode()
    private val inApprovalLineChoicesGoneNames = FlatInApprovalCardText()
    private val inApprovalLineSignedLine = FlatInApprovalSignedLine()
    private val inApprovalMediaAllowances = FlatInApprovalMediaRule()
    private val inApprovalMediaLimits = FlatInApprovalMediaLimit()
    private val inApprovalMediaModel = FlatInApprovalCardText()
    private val inApprovalMediaOutput = FlatInApprovalCardText()
    private val inApprovalMediaProvider = FlatInApprovalCardText()
    private val inApprovalMediaRule = FlatInApprovalMediaRule()
    private val inApprovalNoYesNotHereWhy = FlatInApprovalNotHere()
    private val inApprovalNoYesVaultRefusedCode = FlatVaultCode()
    private val inApprovalOfferDetail = FlatInApprovalCardText()
    private val inApprovalOfferLabel = FlatInApprovalCardText()
    private val inApprovalOfferPale = FlatInApprovalPale()
    private val inApprovalOfferSigns = FlatInApprovalSigns()
    private val inApprovalOpenedTextParagraphs = FlatInApprovalParagraph()
    private val inApprovalPageEnd = FlatInApprovalEnd()
    private val inApprovalPageFiledBy = FlatInApprovalCardText()
    private val inApprovalPageFolderChoice = FlatInApprovalFolderChoice()
    private val inApprovalPageLine = FlatInApprovalLine()
    private val inApprovalPageOptions = FlatInApprovalOffer()
    private val inApprovalPagePlace = FlatInApprovalPlace()
    private val inApprovalPagePrograms = FlatInApprovalPrograms()
    private val inApprovalPageSections = FlatInApprovalChoosing()
    private val inApprovalPageSigned = FlatInApprovalSigned()
    private val inApprovalPageSilence = FlatInApprovalSilence()
    private val inApprovalPageState = FlatInApprovalState()
    private val inApprovalPageText = FlatInApprovalToRead()
    private val inApprovalPageTicksAllow = FlatInApprovalTicksAllow()
    private val inApprovalPageWhat = FlatInApprovalWhat()
    private val inApprovalPageWho = FlatInApprovalWho()
    private val inApprovalPaleCannotBeSignedWhy = FlatInSignedOnlyNo()
    private val inApprovalPaleNotHereNotHereWhy = FlatInApprovalNotHere()
    private val inApprovalParagraphParts = FlatInApprovalPart()
    private val inApprovalPathStepParts = FlatInApprovalPart()
    private val inApprovalProgramsMarkedPrograms = FlatInApprovalParagraph()
    private val inApprovalProgramsMarkedProject = FlatInApprovalParagraph()
    private val inApprovalProgramsPrograms = FlatInApprovalCardText()
    private val inApprovalProgramsProject = FlatInApprovalCardText()
    private val inApprovalProgramsWorktrees = FlatInApprovalWorktrees()
    private val inApprovalSaysItselfCapabilities = FlatInApprovalFact()
    private val inApprovalSaysItselfChanges = FlatInApprovalLabeled()
    private val inApprovalSaysItselfComparison = FlatInApprovalComparison()
    private val inApprovalSaysItselfDryRun = FlatInApprovalDryRun()
    private val inApprovalSaysItselfExplanation = FlatInApprovalLabeled()
    private val inApprovalSaysItselfFacts = FlatInApprovalFact()
    private val inApprovalSaysItselfPreview = FlatInApprovalLabeled()
    private val inApprovalSaysItselfSource = FlatInApprovalSource()
    private val inApprovalSaysItselfTitle = FlatInApprovalCardText()
    private val inApprovalSaysItselfWarnings = FlatInApprovalCardText()
    private val inApprovalSecretGlanceProgramFonso = FlatInSignedNamed()
    private val inApprovalSecretGlanceProgramPart = FlatInSignedPart()
    private val inApprovalSectionLabel = FlatInApprovalCardText()
    private val inApprovalSectionOptions = FlatInApprovalThing()
    private val inApprovalSettledHow = FlatInApprovalEnding()
    private val inApprovalSettledLasting = FlatInSignedPermissionLine()
    private val inApprovalSettledOutcome = FlatInApprovalOutcome()
    private val inApprovalSignedChanges = FlatInApprovalChangeRow()
    private val inApprovalSignedFacts = FlatInSignedFacts()
    private val inApprovalSignedLengths = FlatInSignedChoice()
    private val inApprovalSignedLineTimeTiming = FlatInSignedTiming()
    private val inApprovalSignedLineVaultNotAllowedRefused = FlatInApprovalLeftOut()
    private val inApprovalSignedLineVaultRefusedCode = FlatVaultCode()
    private val inApprovalSignedNoYes = FlatInApprovalNoYes()
    private val inApprovalSignedOnlyNo = FlatInSignedOnlyNo()
    private val inApprovalSignedSaysItself = FlatInApprovalSaysItself()
    private val inApprovalSignedThings = FlatInApprovalSwitch()
    private val inApprovalSignedVault = FlatInApprovalVaultPlace()
    private val inApprovalSignedYes = FlatInApprovalYes()
    private val inApprovalSignsChoice = FlatInApprovalForGood()
    private val inApprovalSignsRows = FlatInApprovalRows()
    private val inApprovalSilenceOptionText = FlatInApprovalCardText()
    private val inApprovalSilenceWordsText = FlatInApprovalCardText()
    private val inApprovalSourceText = FlatInApprovalCardText()
    private val inApprovalStateSettledSettled = FlatInApprovalSettled()
    private val inApprovalStaysOffCannotBeAllowedWhy = FlatInSignedOnlyNo()
    private val inApprovalSwitchLeftOut = FlatVaultCode()
    private val inApprovalSwitchStaysOff = FlatInApprovalStaysOff()
    private val inApprovalTargetLabel = FlatInApprovalCardText()
    private val inApprovalThingDetail = FlatInApprovalCardText()
    private val inApprovalThingLabel = FlatInApprovalCardText()
    private val inApprovalThingTitle = FlatInApprovalCardText()
    private val inApprovalTicksAllowCannotBeSignedWhy = FlatInSignedOnlyNo()
    private val inApprovalTicksAllowThesePermissions = FlatInApprovalForGood()
    private val inApprovalToReadIsIt = FlatInApprovalTextIs()
    private val inApprovalToReadLabel = FlatInApprovalCardText()
    private val inApprovalToolCommand = FlatInApprovalCardText()
    private val inApprovalToolCovers = FlatInApprovalCardText()
    private val inApprovalToolPaths = FlatInApprovalCardText()
    private val inApprovalWhatCapabilities = FlatInApprovalFact()
    private val inApprovalWhatChanges = FlatInApprovalLabeled()
    private val inApprovalWhatCommand = FlatInApprovalCommand()
    private val inApprovalWhatComparison = FlatInApprovalComparison()
    private val inApprovalWhatDryRun = FlatInApprovalDryRun()
    private val inApprovalWhatExplanation = FlatInApprovalLabeled()
    private val inApprovalWhatFacts = FlatInApprovalFact()
    private val inApprovalWhatField = FlatInApprovalField()
    private val inApprovalWhatKind = FlatInApprovalKind()
    private val inApprovalWhatMedia = FlatInApprovalMedia()
    private val inApprovalWhatNote = FlatInApprovalCardText()
    private val inApprovalWhatPreview = FlatInApprovalLabeled()
    private val inApprovalWhatPrompt = FlatInApprovalCardText()
    private val inApprovalWhatSource = FlatInApprovalSource()
    private val inApprovalWhatSpending = FlatInApprovalSpendingFor()
    private val inApprovalWhatTarget = FlatInApprovalTarget()
    private val inApprovalWhatTitle = FlatInApprovalCardText()
    private val inApprovalWhatTool = FlatInApprovalTool()
    private val inApprovalWhatWarnings = FlatInApprovalCardText()
    private val inApprovalWhoFonsoFonso = FlatInApprovalFonso()
    private val inApprovalWhoProgramText = FlatInApprovalCardText()
    private val inApprovalWhoQuickSessionProject = FlatInApprovalCardText()
    private val inApprovalWhoWorkerOf = FlatInApprovalFonso()
    private val inApprovalWhoWorkerTitle = FlatInApprovalCardText()
    private val inApprovalWorktreesFolders = FlatInApprovalCardText()
    private val inApprovalWorktreesMarkedFolders = FlatInApprovalParagraph()
    private val inApprovalYesChoice = FlatInSignedChoice()

    fun inApprovalCheck(from: FlatInApprovalCheck): CheckOfApproval = CheckOfApproval(
        question = inApprovalCardText(from.question(inApprovalCheckQuestion)),
        who = inApprovalWho(from.who(inApprovalCheckWho)),
        place = inApprovalPlace(from.place(inApprovalCheckPlace)),
        option = inApprovalCardText(from.option(inApprovalCheckOption)),
        about = inApprovalCheckAbout(from.about(inApprovalCheckAbout)),
    )

    fun inApprovalCardText(from: FlatInApprovalCardText): CardTextOfApproval = CardTextOfApproval(
        text = from.text(),
        at = inApprovalAt(from.at(inApprovalCardTextAt)),
    )

    fun inApprovalAt(from: FlatInApprovalAt): AtOfApproval = when (val variant = from.variant()) {
        FlatInApprovalAtVariant.Card -> AtOfApproval.Card(path = from.path())
        FlatInApprovalAtVariant.Piece -> AtOfApproval.Piece
        FlatInApprovalAtVariant.AsWritten -> AtOfApproval.AsWritten
        else -> throw BadBytes("AtOfApproval $variant")
    }

    fun inApprovalWho(from: FlatInApprovalWho): WhoOfApproval = when (val variant = from.variant()) {
        FlatInApprovalWhoVariant.Fonso -> WhoOfApproval.Fonso(fonso = inApprovalFonso(from.fonso(inApprovalWhoFonsoFonso)))
        FlatInApprovalWhoVariant.Worker -> WhoOfApproval.Worker(
            of = inApprovalFonso(from.of(inApprovalWhoWorkerOf)),
            title = from.title(inApprovalWhoWorkerTitle)?.let { inApprovalCardText(it) },
        )
        FlatInApprovalWhoVariant.QuickSession -> WhoOfApproval.QuickSession(
            project = from.project(inApprovalWhoQuickSessionProject)?.let { inApprovalCardText(it) },
        )
        FlatInApprovalWhoVariant.Program -> WhoOfApproval.Program(text = inApprovalCardText(from.text(inApprovalWhoProgramText)))
        FlatInApprovalWhoVariant.NotNamed -> WhoOfApproval.NotNamed
        else -> throw BadBytes("WhoOfApproval $variant")
    }

    fun inApprovalFonso(from: FlatInApprovalFonso): FonsoOfApproval = FonsoOfApproval(
        id = from.id(),
        name = from.name(),
        needsId = from.needsId(),
    )

    fun inApprovalPlace(from: FlatInApprovalPlace): PlaceOfApproval = when (val variant = from.variant()) {
        FlatInApprovalPlaceVariant.On -> PlaceOfApproval.On(computer = from.computer())
        FlatInApprovalPlaceVariant.EveryComputer -> PlaceOfApproval.EveryComputer(askedOn = from.askedOn())
        else -> throw BadBytes("PlaceOfApproval $variant")
    }

    fun inApprovalCheckAbout(from: FlatInApprovalCheckAbout): CheckAboutOfApproval = when (val variant = from.variant()) {
        FlatInApprovalCheckAboutVariant.TheCard -> CheckAboutOfApproval.TheCard
        FlatInApprovalCheckAboutVariant.Programs -> CheckAboutOfApproval.Programs(withWorktrees = from.withWorktrees())
        else -> throw BadBytes("CheckAboutOfApproval $variant")
    }

    fun inApprovalGlanceLine(from: FlatInApprovalGlanceLine): GlanceLineOfApproval = when (val variant = from.variant()) {
        FlatInApprovalGlanceLineVariant.Question -> GlanceLineOfApproval.Question(
            question = inApprovalCardText(from.question(inApprovalGlanceLineQuestionQuestion)),
        )
        FlatInApprovalGlanceLineVariant.Sandbox -> GlanceLineOfApproval.Sandbox
        FlatInApprovalGlanceLineVariant.Spending -> GlanceLineOfApproval.Spending
        FlatInApprovalGlanceLineVariant.Media -> GlanceLineOfApproval.Media(
            kind = inApprovalMediaKind(from.kind()),
            output = inApprovalCardText(from.output(inApprovalGlanceLineMediaOutput)),
            estimateNanos = from.estimateNanos(),
            reservationNanos = if (from.hasReservationNanos()) from.reservationNanos() else null,
        )
        FlatInApprovalGlanceLineVariant.Permission -> GlanceLineOfApproval.Permission(
            decision = all.signed.inSignedDecision(from.decision()),
            count = from.count(),
        )
        FlatInApprovalGlanceLineVariant.Secret -> GlanceLineOfApproval.Secret(
            secret = inApprovalSecretGlance(from.secret(inApprovalGlanceLineSecretSecret)),
        )
        FlatInApprovalGlanceLineVariant.Settings -> GlanceLineOfApproval.Settings
        FlatInApprovalGlanceLineVariant.Install -> GlanceLineOfApproval.Install(flow = from.flow())
        FlatInApprovalGlanceLineVariant.VaultAccess -> GlanceLineOfApproval.VaultAccess(
            who = all.signed.inSignedWho(from.who(inApprovalGlanceLineVaultAccessWho)),
            newPlugin = from.newPlugin(),
        )
        FlatInApprovalGlanceLineVariant.RecoveryTransfer -> GlanceLineOfApproval.RecoveryTransfer(
            transferNames = all.signed.inSignedTransferNames(from.transferNames(inApprovalGlanceLineRecoveryTransferTransferNames)),
        )
        FlatInApprovalGlanceLineVariant.RecoveryFile -> GlanceLineOfApproval.RecoveryFile
        FlatInApprovalGlanceLineVariant.Unreadable -> GlanceLineOfApproval.Unreadable
        else -> throw BadBytes("GlanceLineOfApproval $variant")
    }

    fun inApprovalMediaKind(number: Int): MediaKindOfApproval = MediaKindOfApproval.entries[number]

    fun inApprovalSecretGlance(from: FlatInApprovalSecretGlance): SecretGlanceOfApproval = when (val variant = from.variant()) {
        FlatInApprovalSecretGlanceVariant.Use -> SecretGlanceOfApproval.Use(count = from.count())
        FlatInApprovalSecretGlanceVariant.Login -> SecretGlanceOfApproval.Login(
            name = from.name(),
            origins = list(from.originsLength()) { from.origins(it) },
        )
        FlatInApprovalSecretGlanceVariant.Sudo -> SecretGlanceOfApproval.Sudo(user = from.user())
        FlatInApprovalSecretGlanceVariant.Ssh -> SecretGlanceOfApproval.Ssh(host = from.host())
        FlatInApprovalSecretGlanceVariant.Program -> SecretGlanceOfApproval.Program(
            program = from.program(),
            part = all.signed.inSignedPart(from.part(inApprovalSecretGlanceProgramPart)),
            fonso = from.fonso(inApprovalSecretGlanceProgramFonso)?.let { all.signed.inSignedNamed(it) },
        )
        else -> throw BadBytes("SecretGlanceOfApproval $variant")
    }

    fun inApprovalGlanceAsker(from: FlatInApprovalGlanceAsker): GlanceAskerOfApproval = when (val variant = from.variant()) {
        FlatInApprovalGlanceAskerVariant.Person -> GlanceAskerOfApproval.Person(
            person = inApprovalWho(from.person(inApprovalGlanceAskerPersonPerson)),
        )
        FlatInApprovalGlanceAskerVariant.Issuer -> GlanceAskerOfApproval.Issuer(module = from.module())
        FlatInApprovalGlanceAskerVariant.Computer -> GlanceAskerOfApproval.Computer
        FlatInApprovalGlanceAskerVariant.ApprovalNeeded -> GlanceAskerOfApproval.ApprovalNeeded
        else -> throw BadBytes("GlanceAskerOfApproval $variant")
    }

    fun inApprovalPage(from: FlatInApprovalPage): PageOfApproval = PageOfApproval(
        id = from.id(),
        version = VersionOfApproval(from.version()),
        choices = ChoicesVersionOfApproval(from.choices()),
        state = inApprovalState(from.state(inApprovalPageState)),
        place = inApprovalPlace(from.place(inApprovalPagePlace)),
        who = from.who(inApprovalPageWho)?.let { inApprovalWho(it) },
        filedBy = from.filedBy(inApprovalPageFiledBy)?.let { inApprovalCardText(it) },
        what = from.what(inApprovalPageWhat)?.let { inApprovalWhat(it) },
        end = inApprovalEnd(from.end(inApprovalPageEnd)),
        continueUntil = if (from.hasContinueUntil()) from.continueUntil() else null,
        silence = inApprovalSilence(from.silence(inApprovalPageSilence)),
        sections = list(from.sectionsLength()) { inApprovalChoosing(from.sections(inApprovalPageSections, it)) },
        ticksAllow = from.ticksAllow(inApprovalPageTicksAllow)?.let { inApprovalTicksAllow(it) },
        text = from.text(inApprovalPageText)?.let { inApprovalToRead(it) },
        programs = from.programs(inApprovalPagePrograms)?.let { inApprovalPrograms(it) },
        hasLookalikes = from.hasLookalikes(),
        options = list(from.optionsLength()) { inApprovalOffer(from.options(inApprovalPageOptions, it)) },
        folderChoice = from.folderChoice(inApprovalPageFolderChoice)?.let { inApprovalFolderChoice(it) },
        onlyDecline = if (from.hasOnlyDecline()) inApprovalOnlyDecline(from.onlyDecline()) else null,
        signed = from.signed(inApprovalPageSigned)?.let { inApprovalSigned(it) },
        keyNote = if (from.hasKeyNote()) all.approvalstanding.inApprovalstandingNote(from.keyNote()) else null,
        line = from.line(inApprovalPageLine)?.let { inApprovalLine(it) },
    )

    fun inApprovalState(from: FlatInApprovalState): StateOfApproval = when (val variant = from.variant()) {
        FlatInApprovalStateVariant.Looking -> StateOfApproval.Looking
        FlatInApprovalStateVariant.Away -> StateOfApproval.Away
        FlatInApprovalStateVariant.Open -> StateOfApproval.Open(
            without = if (from.hasWithout()) inApprovalWithout(from.without()) else null,
        )
        FlatInApprovalStateVariant.Checking -> StateOfApproval.Checking(option = from.option())
        FlatInApprovalStateVariant.Sending -> StateOfApproval.Sending(option = from.option())
        FlatInApprovalStateVariant.Signing -> StateOfApproval.Signing(length = from.length())
        FlatInApprovalStateVariant.GivesWay -> StateOfApproval.GivesWay
        FlatInApprovalStateVariant.AtTheVault -> StateOfApproval.AtTheVault(step = inApprovalAtVault(from.step()))
        FlatInApprovalStateVariant.Unsure -> StateOfApproval.Unsure
        FlatInApprovalStateVariant.NotKnown -> StateOfApproval.NotKnown
        FlatInApprovalStateVariant.Over -> StateOfApproval.Over
        FlatInApprovalStateVariant.Settled -> StateOfApproval.Settled(
            settled = inApprovalSettled(from.settled(inApprovalStateSettledSettled)),
        )
        FlatInApprovalStateVariant.Unreadable -> StateOfApproval.Unreadable
        FlatInApprovalStateVariant.Gone -> StateOfApproval.Gone(gone = inApprovalGone(from.gone()))
        FlatInApprovalStateVariant.HasItsOwnPage -> StateOfApproval.HasItsOwnPage
        else -> throw BadBytes("StateOfApproval $variant")
    }

    fun inApprovalWithout(number: Int): WithoutOfApproval = WithoutOfApproval.entries[number]

    fun inApprovalAtVault(number: Int): AtVaultOfApproval = AtVaultOfApproval.entries[number]

    fun inApprovalSettled(from: FlatInApprovalSettled): SettledOfApproval = SettledOfApproval(
        how = inApprovalEnding(from.how(inApprovalSettledHow)),
        by = inApprovalBy(from.by()),
        at = if (from.hasAt()) from.at() else null,
        lasting = list(from.lastingLength()) { all.signed.inSignedPermissionLine(from.lasting(inApprovalSettledLasting, it)) },
        outcome = from.outcome(inApprovalSettledOutcome)?.let { inApprovalOutcome(it) },
        replacedBy = from.replacedBy(),
    )

    fun inApprovalEnding(from: FlatInApprovalEnding): EndingOfApproval = when (val variant = from.variant()) {
        FlatInApprovalEndingVariant.Allowed -> EndingOfApproval.Allowed(
            text = from.text(inApprovalEndingAllowedText)?.let { inApprovalCardText(it) },
        )
        FlatInApprovalEndingVariant.ApprovalRecorded -> EndingOfApproval.ApprovalRecorded
        FlatInApprovalEndingVariant.Declined -> EndingOfApproval.Declined(
            text = from.text(inApprovalEndingDeclinedText)?.let { inApprovalCardText(it) },
        )
        FlatInApprovalEndingVariant.Unclear -> EndingOfApproval.Unclear(
            text = from.text(inApprovalEndingUnclearText)?.let { inApprovalCardText(it) },
        )
        FlatInApprovalEndingVariant.Expired -> EndingOfApproval.Expired
        FlatInApprovalEndingVariant.Withdrawn -> EndingOfApproval.Withdrawn
        FlatInApprovalEndingVariant.AccessAdded -> EndingOfApproval.AccessAdded
        FlatInApprovalEndingVariant.PersonStopped -> EndingOfApproval.PersonStopped
        else -> throw BadBytes("EndingOfApproval $variant")
    }

    fun inApprovalBy(number: Int): ByOfApproval = ByOfApproval.entries[number]

    fun inApprovalOutcome(from: FlatInApprovalOutcome): OutcomeOfApproval = when (val variant = from.variant()) {
        FlatInApprovalOutcomeVariant.Awaited -> OutcomeOfApproval.Awaited
        FlatInApprovalOutcomeVariant.Done -> OutcomeOfApproval.Done
        FlatInApprovalOutcomeVariant.NotDone -> OutcomeOfApproval.NotDone(reason = from.reason())
        FlatInApprovalOutcomeVariant.NotKnown -> OutcomeOfApproval.NotKnown
        FlatInApprovalOutcomeVariant.Other -> OutcomeOfApproval.Other(word = from.word())
        else -> throw BadBytes("OutcomeOfApproval $variant")
    }

    fun inApprovalGone(number: Int): GoneOfApproval = GoneOfApproval.entries[number]

    fun inApprovalWhat(from: FlatInApprovalWhat): WhatOfApproval = WhatOfApproval(
        kind = inApprovalKind(from.kind(inApprovalWhatKind)),
        media = from.media(inApprovalWhatMedia)?.let { inApprovalMedia(it) },
        spending = from.spending(inApprovalWhatSpending)?.let { inApprovalSpendingFor(it) },
        title = from.title(inApprovalWhatTitle)?.let { inApprovalCardText(it) },
        prompt = from.prompt(inApprovalWhatPrompt)?.let { inApprovalCardText(it) },
        target = from.target(inApprovalWhatTarget)?.let { inApprovalTarget(it) },
        command = from.command(inApprovalWhatCommand)?.let { inApprovalCommand(it) },
        tool = from.tool(inApprovalWhatTool)?.let { inApprovalTool(it) },
        note = from.note(inApprovalWhatNote)?.let { inApprovalCardText(it) },
        facts = list(from.factsLength()) { inApprovalFact(from.facts(inApprovalWhatFacts, it)) },
        explanation = from.explanation(inApprovalWhatExplanation)?.let { inApprovalLabeled(it) },
        changes = from.changes(inApprovalWhatChanges)?.let { inApprovalLabeled(it) },
        warnings = list(from.warningsLength()) { inApprovalCardText(from.warnings(inApprovalWhatWarnings, it)) },
        comparison = from.comparison(inApprovalWhatComparison)?.let { inApprovalComparison(it) },
        capabilities = list(from.capabilitiesLength()) { inApprovalFact(from.capabilities(inApprovalWhatCapabilities, it)) },
        preview = from.preview(inApprovalWhatPreview)?.let { inApprovalLabeled(it) },
        source = from.source(inApprovalWhatSource)?.let { inApprovalSource(it) },
        dryRun = from.dryRun(inApprovalWhatDryRun)?.let { inApprovalDryRun(it) },
        field = from.field(inApprovalWhatField)?.let { inApprovalField(it) },
        hasSignIn = from.hasSignIn(),
    )

    fun inApprovalKind(from: FlatInApprovalKind): KindOfApproval = when (val variant = from.variant()) {
        FlatInApprovalKindVariant.Consent -> KindOfApproval.Consent
        FlatInApprovalKindVariant.ToolPermission -> KindOfApproval.ToolPermission
        FlatInApprovalKindVariant.MacosPermission -> KindOfApproval.MacosPermission
        FlatInApprovalKindVariant.SandboxEscape -> KindOfApproval.SandboxEscape
        FlatInApprovalKindVariant.Install -> KindOfApproval.Install
        FlatInApprovalKindVariant.FlowDecision -> KindOfApproval.FlowDecision
        FlatInApprovalKindVariant.Permission -> KindOfApproval.Permission
        FlatInApprovalKindVariant.Settings -> KindOfApproval.Settings
        FlatInApprovalKindVariant.SecretUse -> KindOfApproval.SecretUse
        FlatInApprovalKindVariant.VaultAccess -> KindOfApproval.VaultAccess
        FlatInApprovalKindVariant.RecoveryTransfer -> KindOfApproval.RecoveryTransfer
        FlatInApprovalKindVariant.RecoveryFile -> KindOfApproval.RecoveryFile
        FlatInApprovalKindVariant.Other -> KindOfApproval.Other(word = from.word())
        else -> throw BadBytes("KindOfApproval $variant")
    }

    fun inApprovalMedia(from: FlatInApprovalMedia): MediaOfApproval = MediaOfApproval(
        agentId = from.agentId(),
        projectId = from.projectId(),
        workspaceId = from.workspaceId(),
        requestId = from.requestId(),
        kind = inApprovalMediaKind(from.kind()),
        output = inApprovalCardText(from.output(inApprovalMediaOutput)),
        provider = inApprovalCardText(from.provider(inApprovalMediaProvider)),
        model = inApprovalCardText(from.model(inApprovalMediaModel)),
        estimateNanos = from.estimateNanos(),
        maximumNanos = if (from.hasMaximumNanos()) from.maximumNanos() else null,
        reason = inApprovalMediaReason(from.reason()),
        rule = from.rule(inApprovalMediaRule)?.let { inApprovalMediaRule(it) },
        allowances = list(from.allowancesLength()) { inApprovalMediaRule(from.allowances(inApprovalMediaAllowances, it)) },
        limits = list(from.limitsLength()) { inApprovalMediaLimit(from.limits(inApprovalMediaLimits, it)) },
    )

    fun inApprovalMediaReason(number: Int): MediaReasonOfApproval = MediaReasonOfApproval.entries[number]

    fun inApprovalMediaRule(from: FlatInApprovalMediaRule): MediaRuleOfApproval = MediaRuleOfApproval(
        ruleId = from.ruleId(),
        scope = from.scope(),
        id = from.id(),
        covers = from.covers(),
        mode = from.mode(),
        period = from.period(),
        limitNanos = if (from.hasLimitNanos()) from.limitNanos() else null,
        spentNanos = if (from.hasSpentNanos()) from.spentNanos() else null,
        remainingNanos = if (from.hasRemainingNanos()) from.remainingNanos() else null,
    )

    fun inApprovalMediaLimit(from: FlatInApprovalMediaLimit): MediaLimitOfApproval = MediaLimitOfApproval(
        scope = from.scope(),
        id = from.id(),
        period = from.period(),
        limitNanos = from.limitNanos(),
        spentNanos = if (from.hasSpentNanos()) from.spentNanos() else null,
        remainingNanos = from.remainingNanos(),
        resetsAtMs = if (from.hasResetsAtMs()) from.resetsAtMs() else null,
        extensions = from.extensions(),
    )

    fun inApprovalSpendingFor(from: FlatInApprovalSpendingFor): SpendingForOfApproval = SpendingForOfApproval(
        agentId = from.agentId(),
        projectId = from.projectId(),
        credentialId = from.credentialId(),
    )

    fun inApprovalTarget(from: FlatInApprovalTarget): TargetOfApproval = TargetOfApproval(
        kind = from.kind(),
        label = inApprovalCardText(from.label(inApprovalTargetLabel)),
        id = from.id(),
        isNamed = from.isNamed(),
    )

    fun inApprovalCommand(from: FlatInApprovalCommand): CommandOfApproval = CommandOfApproval(
        text = inApprovalCardText(from.text(inApprovalCommandText)),
        folder = inApprovalCardText(from.folder(inApprovalCommandFolder)),
        shell = inApprovalCardText(from.shell(inApprovalCommandShell)),
        marked = inApprovalCommandParts(from.marked(inApprovalCommandMarked)),
        level = from.level(),
        keepsRunning = from.keepsRunning(),
        reason = inApprovalCardText(from.reason(inApprovalCommandReason)),
        note = from.note(inApprovalCommandNote)?.let { inApprovalCardText(it) },
    )

    fun inApprovalCommandParts(from: FlatInApprovalCommandParts): CommandPartsOfApproval = CommandPartsOfApproval(
        lines = list(from.linesLength()) { inApprovalParagraph(from.lines(inApprovalCommandPartsLines, it)) },
        folder = inApprovalParagraph(from.folder(inApprovalCommandPartsFolder)),
        shell = inApprovalParagraph(from.shell(inApprovalCommandPartsShell)),
    )

    fun inApprovalParagraph(from: FlatInApprovalParagraph): ParagraphOfApproval = ParagraphOfApproval(
        parts = list(from.partsLength()) { inApprovalPart(from.parts(inApprovalParagraphParts, it)) },
    )

    fun inApprovalPart(from: FlatInApprovalPart): PartOfApproval = when (val variant = from.variant()) {
        FlatInApprovalPartVariant.Words -> PartOfApproval.Words(text = from.text())
        FlatInApprovalPartVariant.Code -> PartOfApproval.Code(text = from.text())
        FlatInApprovalPartVariant.Lookalike -> PartOfApproval.Lookalike(text = from.text())
        else -> throw BadBytes("PartOfApproval $variant")
    }

    fun inApprovalTool(from: FlatInApprovalTool): ToolOfApproval = ToolOfApproval(
        command = from.command(inApprovalToolCommand)?.let { inApprovalCardText(it) },
        paths = list(from.pathsLength()) { inApprovalCardText(from.paths(inApprovalToolPaths, it)) },
        covers = from.covers(inApprovalToolCovers)?.let { inApprovalCardText(it) },
        operation = from.operation(),
        home = from.home(),
        suggestedIs = from.suggestedIs(),
        hasLastingYes = from.hasLastingYes(),
    )

    fun inApprovalFact(from: FlatInApprovalFact): FactOfApproval = FactOfApproval(
        label = inApprovalCardText(from.label(inApprovalFactLabel)),
        value = inApprovalCardText(from.value(inApprovalFactValue)),
    )

    fun inApprovalLabeled(from: FlatInApprovalLabeled): LabeledOfApproval = LabeledOfApproval(
        label = inApprovalCardText(from.label(inApprovalLabeledLabel)),
        text = inApprovalCardText(from.text(inApprovalLabeledText)),
    )

    fun inApprovalComparison(from: FlatInApprovalComparison): ComparisonOfApproval = ComparisonOfApproval(
        against = inApprovalCardText(from.against(inApprovalComparisonAgainst)),
        note = from.note(inApprovalComparisonNote)?.let { inApprovalCardText(it) },
        rows = list(from.rowsLength()) { inApprovalDifference(from.rows(inApprovalComparisonRows, it)) },
    )

    fun inApprovalDifference(from: FlatInApprovalDifference): DifferenceOfApproval = DifferenceOfApproval(
        label = inApprovalCardText(from.label(inApprovalDifferenceLabel)),
        change = inApprovalChange(from.change(inApprovalDifferenceChange)),
    )

    fun inApprovalChange(from: FlatInApprovalChange): ChangeOfApproval = when (val variant = from.variant()) {
        FlatInApprovalChangeVariant.Changed -> ChangeOfApproval.Changed(
            before = from.before(inApprovalChangeChangedBefore)?.let { inApprovalCardText(it) },
            after = inApprovalCardText(from.after(inApprovalChangeChangedAfter)),
        )
        FlatInApprovalChangeVariant.Added -> ChangeOfApproval.Added(text = inApprovalCardText(from.text(inApprovalChangeAddedText)))
        FlatInApprovalChangeVariant.Removed -> ChangeOfApproval.Removed(text = inApprovalCardText(from.text(inApprovalChangeRemovedText)))
        FlatInApprovalChangeVariant.Other -> ChangeOfApproval.Other(
            list = list(from.listLength()) { inApprovalCardText(from.list(inApprovalChangeOtherList, it)) },
        )
        else -> throw BadBytes("ChangeOfApproval $variant")
    }

    fun inApprovalSource(from: FlatInApprovalSource): SourceOfApproval = SourceOfApproval(
        language = from.language(),
        text = inApprovalCardText(from.text(inApprovalSourceText)),
    )

    fun inApprovalDryRun(from: FlatInApprovalDryRun): DryRunOfApproval = DryRunOfApproval(
        summary = inApprovalCardText(from.summary(inApprovalDryRunSummary)),
        would = list(from.wouldLength()) { inApprovalCardText(from.would(inApprovalDryRunWould, it)) },
        problems = list(from.problemsLength()) { inApprovalCardText(from.problems(inApprovalDryRunProblems, it)) },
    )

    fun inApprovalField(from: FlatInApprovalField): FieldOfApproval = FieldOfApproval(
        version = VersionOfApproval(from.version()),
        label = inApprovalCardText(from.label(inApprovalFieldLabel)),
        requester = from.requester(inApprovalFieldRequester)?.let { inApprovalCardText(it) },
        maxBytes = from.maxBytes(),
        state = inApprovalFieldState(from.state()),
        cleared = from.cleared(),
    )

    fun inApprovalFieldState(number: Int): FieldStateOfApproval = FieldStateOfApproval.entries[number]

    fun inApprovalEnd(from: FlatInApprovalEnd): EndOfApproval = when (val variant = from.variant()) {
        FlatInApprovalEndVariant.Never -> EndOfApproval.Never
        FlatInApprovalEndVariant.At -> EndOfApproval.At(at = from.at())
        FlatInApprovalEndVariant.NotKnown -> EndOfApproval.NotKnown
        else -> throw BadBytes("EndOfApproval $variant")
    }

    fun inApprovalSilence(from: FlatInApprovalSilence): SilenceOfApproval = when (val variant = from.variant()) {
        FlatInApprovalSilenceVariant.Words -> SilenceOfApproval.Words(text = inApprovalCardText(from.text(inApprovalSilenceWordsText)))
        FlatInApprovalSilenceVariant.Option -> SilenceOfApproval.Option(text = inApprovalCardText(from.text(inApprovalSilenceOptionText)))
        FlatInApprovalSilenceVariant.NotSaid -> SilenceOfApproval.NotSaid
        else -> throw BadBytes("SilenceOfApproval $variant")
    }

    fun inApprovalChoosing(from: FlatInApprovalChoosing): ChoosingOfApproval = ChoosingOfApproval(
        section = inApprovalSection(from.section(inApprovalChoosingSection)),
        chosen = list(from.chosenLength()) { from.chosen(it) },
        rows = list(from.rowsLength()) { inApprovalTicked(from.rows(inApprovalChoosingRows, it)) },
        fits = from.fits(),
    )

    fun inApprovalSection(from: FlatInApprovalSection): SectionOfApproval = SectionOfApproval(
        key = from.key(),
        label = inApprovalCardText(from.label(inApprovalSectionLabel)),
        itemNoun = from.itemNoun(),
        min = from.min(),
        max = from.max(),
        options = list(from.optionsLength()) { inApprovalThing(from.options(inApprovalSectionOptions, it)) },
        signsGrants = from.signsGrants(),
    )

    fun inApprovalThing(from: FlatInApprovalThing): ThingOfApproval = ThingOfApproval(
        id = from.id(),
        label = inApprovalCardText(from.label(inApprovalThingLabel)),
        title = inApprovalCardText(from.title(inApprovalThingTitle)),
        detail = from.detail(inApprovalThingDetail)?.let { inApprovalCardText(it) },
        within = from.within(),
        staysOut = from.staysOut(),
        more = if (from.hasMore()) from.more() else null,
    )

    fun inApprovalTicked(from: FlatInApprovalTicked): TickedOfApproval = TickedOfApproval(
        mark = all.ticklist.inTicklistMark(from.mark()),
        canChange = from.canChange(),
        noLongerFollows = from.noLongerFollows(),
    )

    fun inApprovalTicksAllow(from: FlatInApprovalTicksAllow, last: TicksAllowOfApproval? = null): TicksAllowOfApproval = when (val variant = from.variant()) {
        FlatInApprovalTicksAllowVariant.Reading -> TicksAllowOfApproval.Reading
        FlatInApprovalTicksAllowVariant.These -> TicksAllowOfApproval.These(
            permissions = if (from.permissionsSame()) before((last as? TicksAllowOfApproval.These)).permissions else list(from.permissionsLength()) { inApprovalForGood(from.permissions(inApprovalTicksAllowThesePermissions, it)) },
        )
        FlatInApprovalTicksAllowVariant.NotRead -> TicksAllowOfApproval.NotRead
        FlatInApprovalTicksAllowVariant.CannotBeSigned -> TicksAllowOfApproval.CannotBeSigned(
            why = all.signed.inSignedOnlyNo(from.why(inApprovalTicksAllowCannotBeSignedWhy)),
        )
        else -> throw BadBytes("TicksAllowOfApproval $variant")
    }

    fun inApprovalForGood(from: FlatInApprovalForGood): ForGoodOfApproval = ForGoodOfApproval(
        section = from.section(),
        lines = list(from.linesLength()) { all.signed.inSignedPermissionLine(from.lines(inApprovalForGoodLines, it)) },
        permission = all.signed.inSignedPermission(from.permission(inApprovalForGoodPermission)),
        lasts = all.signed.inSignedLasts(from.lasts(inApprovalForGoodLasts)),
    )

    fun inApprovalToRead(from: FlatInApprovalToRead): ToReadOfApproval = ToReadOfApproval(
        label = inApprovalCardText(from.label(inApprovalToReadLabel)),
        `is` = inApprovalTextIs(from.isIt(inApprovalToReadIsIt)),
    )

    fun inApprovalTextIs(from: FlatInApprovalTextIs): TextIsOfApproval = when (val variant = from.variant()) {
        FlatInApprovalTextIsVariant.Opening -> TextIsOfApproval.Opening
        FlatInApprovalTextIsVariant.Here -> TextIsOfApproval.Here(text = TextIdOfApproval(from.text()), wasRead = from.wasRead())
        FlatInApprovalTextIsVariant.Failed -> TextIsOfApproval.Failed
        FlatInApprovalTextIsVariant.NotOnThisPhone -> TextIsOfApproval.NotOnThisPhone
        else -> throw BadBytes("TextIsOfApproval $variant")
    }

    fun inApprovalPrograms(from: FlatInApprovalPrograms): ProgramsOfApproval = ProgramsOfApproval(
        project = inApprovalCardText(from.project(inApprovalProgramsProject)),
        markedProject = inApprovalParagraph(from.markedProject(inApprovalProgramsMarkedProject)),
        programs = list(from.programsLength()) { inApprovalCardText(from.programs(inApprovalProgramsPrograms, it)) },
        markedPrograms = list(from.markedProgramsLength()) { inApprovalParagraph(from.markedPrograms(inApprovalProgramsMarkedPrograms, it)) },
        worktrees = from.worktrees(inApprovalProgramsWorktrees)?.let { inApprovalWorktrees(it) },
        are = inApprovalProgramsAre(from.are()),
    )

    fun inApprovalWorktrees(from: FlatInApprovalWorktrees): WorktreesOfApproval = WorktreesOfApproval(
        folders = list(from.foldersLength()) { inApprovalCardText(from.folders(inApprovalWorktreesFolders, it)) },
        markedFolders = list(from.markedFoldersLength()) { inApprovalParagraph(from.markedFolders(inApprovalWorktreesMarkedFolders, it)) },
        isTicked = from.isTicked(),
    )

    fun inApprovalProgramsAre(number: Int): ProgramsAreOfApproval = ProgramsAreOfApproval.entries[number]

    fun inApprovalOffer(from: FlatInApprovalOffer): OfferOfApproval = OfferOfApproval(
        id = from.id(),
        label = inApprovalCardText(from.label(inApprovalOfferLabel)),
        detail = from.detail(inApprovalOfferDetail)?.let { inApprovalCardText(it) },
        allows = from.allows(),
        isDangerous = from.isDangerous(),
        takesTwoTaps = from.takesTwoTaps(),
        isArmed = from.isArmed(),
        needsCheck = from.needsCheck(),
        thenATapIsEnough = from.thenATapIsEnough(),
        signs = from.signs(inApprovalOfferSigns)?.let { inApprovalSigns(it) },
        pale = from.pale(inApprovalOfferPale)?.let { inApprovalPale(it) },
        isReady = from.isReady(),
        waitsForTheEnd = from.waitsForTheEnd(),
    )

    fun inApprovalSigns(from: FlatInApprovalSigns): SignsOfApproval = SignsOfApproval(
        choice = from.choice(inApprovalSignsChoice)?.let { inApprovalForGood(it) },
        rows = from.rows(inApprovalSignsRows)?.let { inApprovalRows(it) },
    )

    fun inApprovalRows(from: FlatInApprovalRows): RowsOfApproval = RowsOfApproval(
        id = RowsIdOfApproval(from.id()),
        onASheet = from.onASheet(),
        wasRead = from.wasRead(),
    )

    fun inApprovalPale(from: FlatInApprovalPale): PaleOfApproval = when (val variant = from.variant()) {
        FlatInApprovalPaleVariant.CannotBeSigned -> PaleOfApproval.CannotBeSigned(
            why = all.signed.inSignedOnlyNo(from.why(inApprovalPaleCannotBeSignedWhy)),
        )
        FlatInApprovalPaleVariant.ComputerTooOld -> PaleOfApproval.ComputerTooOld
        FlatInApprovalPaleVariant.NotReadYet -> PaleOfApproval.NotReadYet
        FlatInApprovalPaleVariant.NotHere -> PaleOfApproval.NotHere(
            why = inApprovalNotHere(from.notHereWhy(inApprovalPaleNotHereNotHereWhy)),
        )
        else -> throw BadBytes("PaleOfApproval $variant")
    }

    fun inApprovalNotHere(from: FlatInApprovalNotHere): NotHereOfApproval = when (val variant = from.variant()) {
        FlatInApprovalNotHereVariant.Preparing -> NotHereOfApproval.Preparing
        FlatInApprovalNotHereVariant.NoScreenLock -> NotHereOfApproval.NoScreenLock
        FlatInApprovalNotHereVariant.NoFinger -> NotHereOfApproval.NoFinger
        FlatInApprovalNotHereVariant.NoSensor -> NotHereOfApproval.NoSensor
        FlatInApprovalNotHereVariant.NotAccepted -> NotHereOfApproval.NotAccepted
        FlatInApprovalNotHereVariant.NotAcceptedAtTheVault -> NotHereOfApproval.NotAcceptedAtTheVault
        FlatInApprovalNotHereVariant.VaultTakesNoPhones -> NotHereOfApproval.VaultTakesNoPhones
        FlatInApprovalNotHereVariant.VaultRefusesThisPhone -> NotHereOfApproval.VaultRefusesThisPhone
        FlatInApprovalNotHereVariant.VaultWantsAWord -> NotHereOfApproval.VaultWantsAWord(phone = from.phone())
        FlatInApprovalNotHereVariant.VaultIsElsewhere -> NotHereOfApproval.VaultIsElsewhere
        FlatInApprovalNotHereVariant.VaultIsAway -> NotHereOfApproval.VaultIsAway
        else -> throw BadBytes("NotHereOfApproval $variant")
    }

    fun inApprovalFolderChoice(from: FlatInApprovalFolderChoice): FolderChoiceOfApproval = FolderChoiceOfApproval(
        chosen = all.cardwords.inCardwordsChoice(from.chosen(inApprovalFolderChoiceChosen)),
        offered = list(from.offeredLength()) { all.cardwords.inCardwordsChoice(from.offered(inApprovalFolderChoiceOffered, it)) },
    )

    fun inApprovalOnlyDecline(number: Int): OnlyDeclineOfApproval = OnlyDeclineOfApproval.entries[number]

    fun inApprovalSigned(from: FlatInApprovalSigned): SignedOfApproval = SignedOfApproval(
        facts = from.facts(inApprovalSignedFacts)?.let { all.signed.inSignedFacts(it) },
        onlyNo = list(from.onlyNoLength()) { all.signed.inSignedOnlyNo(from.onlyNo(inApprovalSignedOnlyNo, it)) },
        saysItself = from.saysItself(inApprovalSignedSaysItself)?.let { inApprovalSaysItself(it) },
        changes = list(from.changesLength()) { inApprovalChangeRow(from.changes(inApprovalSignedChanges, it)) },
        noDoes = inApprovalNoDoes(from.noDoes()),
        things = list(from.thingsLength()) { inApprovalSwitch(from.things(inApprovalSignedThings, it)) },
        lengths = list(from.lengthsLength()) { all.signed.inSignedChoice(from.lengths(inApprovalSignedLengths, it)) },
        length = from.length(),
        yes = from.yes(inApprovalSignedYes)?.let { inApprovalYes(it) },
        noYes = from.noYes(inApprovalSignedNoYes)?.let { inApprovalNoYes(it) },
        vault = from.vault(inApprovalSignedVault)?.let { inApprovalVaultPlace(it) },
    )

    fun inApprovalSaysItself(from: FlatInApprovalSaysItself): SaysItselfOfApproval = SaysItselfOfApproval(
        title = from.title(inApprovalSaysItselfTitle)?.let { inApprovalCardText(it) },
        explanation = from.explanation(inApprovalSaysItselfExplanation)?.let { inApprovalLabeled(it) },
        changes = from.changes(inApprovalSaysItselfChanges)?.let { inApprovalLabeled(it) },
        warnings = list(from.warningsLength()) { inApprovalCardText(from.warnings(inApprovalSaysItselfWarnings, it)) },
        comparison = from.comparison(inApprovalSaysItselfComparison)?.let { inApprovalComparison(it) },
        capabilities = list(from.capabilitiesLength()) { inApprovalFact(from.capabilities(inApprovalSaysItselfCapabilities, it)) },
        preview = from.preview(inApprovalSaysItselfPreview)?.let { inApprovalLabeled(it) },
        source = from.source(inApprovalSaysItselfSource)?.let { inApprovalSource(it) },
        dryRun = from.dryRun(inApprovalSaysItselfDryRun)?.let { inApprovalDryRun(it) },
        facts = list(from.factsLength()) { inApprovalFact(from.facts(inApprovalSaysItselfFacts, it)) },
    )

    fun inApprovalChangeRow(from: FlatInApprovalChangeRow): ChangeRowOfApproval = ChangeRowOfApproval(
        change = from.change(),
        loosens = from.loosens(),
        words = from.words(inApprovalChangeRowWords)?.let { inApprovalChangeWords(it) },
        changedBy = from.changedBy(inApprovalChangeRowChangedBy)?.let { inApprovalChangedBy(it) },
    )

    fun inApprovalChangeWords(from: FlatInApprovalChangeWords): ChangeWordsOfApproval = ChangeWordsOfApproval(
        module = list(from.moduleLength()) { inApprovalPart(from.module(inApprovalChangeWordsModule, it)) },
        title = list(from.titleLength()) { inApprovalPart(from.title(inApprovalChangeWordsTitle, it)) },
        from = list(from.fromLength()) { inApprovalPart(from.from(inApprovalChangeWordsFrom, it)) },
        to = list(from.toLength()) { inApprovalPart(from.to(inApprovalChangeWordsTo, it)) },
    )

    fun inApprovalChangedBy(from: FlatInApprovalChangedBy): ChangedByOfApproval = ChangedByOfApproval(
        authors = list(from.authorsLength()) { inApprovalAuthor(from.authors(inApprovalChangedByAuthors, it)) },
        others = from.others(),
    )

    fun inApprovalAuthor(from: FlatInApprovalAuthor): AuthorOfApproval = AuthorOfApproval(
        who = inApprovalWho(from.who(inApprovalAuthorWho)),
        byCommand = from.byCommand(),
        wrote = from.wrote(inApprovalAuthorWrote)?.let { inApprovalCardText(it) },
    )

    fun inApprovalNoDoes(number: Int): NoDoesOfApproval = NoDoesOfApproval.entries[number]

    fun inApprovalSwitch(from: FlatInApprovalSwitch): SwitchOfApproval = SwitchOfApproval(
        id = from.id(),
        isOn = from.isOn(),
        canChange = from.canChange(),
        staysOff = from.staysOff(inApprovalSwitchStaysOff)?.let { inApprovalStaysOff(it) },
        leftOut = from.leftOut(inApprovalSwitchLeftOut)?.let { all.wire.vaultCode(it) },
    )

    fun inApprovalStaysOff(from: FlatInApprovalStaysOff): StaysOffOfApproval = when (val variant = from.variant()) {
        FlatInApprovalStaysOffVariant.CannotBeAllowed -> StaysOffOfApproval.CannotBeAllowed(
            why = all.signed.inSignedOnlyNo(from.why(inApprovalStaysOffCannotBeAllowedWhy)),
        )
        FlatInApprovalStaysOffVariant.Over -> StaysOffOfApproval.Over
        else -> throw BadBytes("StaysOffOfApproval $variant")
    }

    fun inApprovalYes(from: FlatInApprovalYes): YesOfApproval = YesOfApproval(
        choice = all.signed.inSignedChoice(from.choice(inApprovalYesChoice)),
        things = list(from.thingsLength()) { from.things(it) },
        isArmed = from.isArmed(),
    )

    fun inApprovalNoYes(from: FlatInApprovalNoYes): NoYesOfApproval = when (val variant = from.variant()) {
        FlatInApprovalNoYesVariant.OnlyNo -> NoYesOfApproval.OnlyNo
        FlatInApprovalNoYesVariant.WordsNotReadable -> NoYesOfApproval.WordsNotReadable
        FlatInApprovalNoYesVariant.NoComputerName -> NoYesOfApproval.NoComputerName
        FlatInApprovalNoYesVariant.VaultRefused -> NoYesOfApproval.VaultRefused(code = all.wire.vaultCode(from.code(inApprovalNoYesVaultRefusedCode)))
        FlatInApprovalNoYesVariant.RequestOver -> NoYesOfApproval.RequestOver
        FlatInApprovalNoYesVariant.ComputerTooOld -> NoYesOfApproval.ComputerTooOld
        FlatInApprovalNoYesVariant.NotReadYet -> NoYesOfApproval.NotReadYet
        FlatInApprovalNoYesVariant.NotHere -> NoYesOfApproval.NotHere(why = inApprovalNotHere(from.why(inApprovalNoYesNotHereWhy)))
        FlatInApprovalNoYesVariant.NothingOn -> NoYesOfApproval.NothingOn(why = all.signed.inSignedNothingOn(from.nothingOnWhy()))
        else -> throw BadBytes("NoYesOfApproval $variant")
    }

    fun inApprovalVaultPlace(from: FlatInApprovalVaultPlace): VaultPlaceOfApproval = VaultPlaceOfApproval(
        id = from.id(),
        name = from.name(),
    )

    fun inApprovalLine(from: FlatInApprovalLine): LineOfApproval = when (val variant = from.variant()) {
        FlatInApprovalLineVariant.Changed -> LineOfApproval.Changed
        FlatInApprovalLineVariant.ChoicesGone -> LineOfApproval.ChoicesGone(
            names = list(from.namesLength()) { inApprovalCardText(from.names(inApprovalLineChoicesGoneNames, it)) },
            more = from.more(),
        )
        FlatInApprovalLineVariant.Replaced -> LineOfApproval.Replaced
        FlatInApprovalLineVariant.TextChanged -> LineOfApproval.TextChanged
        FlatInApprovalLineVariant.WrongChoices -> LineOfApproval.WrongChoices(section = from.section())
        FlatInApprovalLineVariant.NothingApproved -> LineOfApproval.NothingApproved
        FlatInApprovalLineVariant.ConfirmationNowNeeded -> LineOfApproval.ConfirmationNowNeeded
        FlatInApprovalLineVariant.NoCheck -> LineOfApproval.NoCheck(why = inApprovalNoCheck(from.why()))
        FlatInApprovalLineVariant.NotOffered -> LineOfApproval.NotOffered
        FlatInApprovalLineVariant.PhoneNotAccepted -> LineOfApproval.PhoneNotAccepted
        FlatInApprovalLineVariant.YesNotAccepted -> LineOfApproval.YesNotAccepted
        FlatInApprovalLineVariant.NotAnswered -> LineOfApproval.NotAnswered
        FlatInApprovalLineVariant.NotSent -> LineOfApproval.NotSent
        FlatInApprovalLineVariant.Signed -> LineOfApproval.Signed(line = inApprovalSignedLine(from.line(inApprovalLineSignedLine)))
        else -> throw BadBytes("LineOfApproval $variant")
    }

    fun inApprovalNoCheck(number: Int): NoCheckOfApproval = NoCheckOfApproval.entries[number]

    fun inApprovalSignedLine(from: FlatInApprovalSignedLine): SignedLineOfApproval = when (val variant = from.variant()) {
        FlatInApprovalSignedLineVariant.ChangedMeanwhile -> SignedLineOfApproval.ChangedMeanwhile
        FlatInApprovalSignedLineVariant.WrongSignature -> SignedLineOfApproval.WrongSignature
        FlatInApprovalSignedLineVariant.CannotBeWritten -> SignedLineOfApproval.CannotBeWritten
        FlatInApprovalSignedLineVariant.Time -> SignedLineOfApproval.Time(
            timing = all.signed.inSignedTiming(from.timing(inApprovalSignedLineTimeTiming)),
        )
        FlatInApprovalSignedLineVariant.NotVerified -> SignedLineOfApproval.NotVerified
        FlatInApprovalSignedLineVariant.TapNotSetUp -> SignedLineOfApproval.TapNotSetUp
        FlatInApprovalSignedLineVariant.VaultNotAllowed -> SignedLineOfApproval.VaultNotAllowed(
            granted = list(from.grantedLength()) { from.granted(it) },
            refused = list(from.refusedLength()) { inApprovalLeftOut(from.refused(inApprovalSignedLineVaultNotAllowedRefused, it)) },
        )
        FlatInApprovalSignedLineVariant.VaultRefused -> SignedLineOfApproval.VaultRefused(
            code = all.wire.vaultCode(from.code(inApprovalSignedLineVaultRefusedCode)),
        )
        FlatInApprovalSignedLineVariant.VaultNotReached -> SignedLineOfApproval.VaultNotReached
        else -> throw BadBytes("SignedLineOfApproval $variant")
    }

    fun inApprovalLeftOut(from: FlatInApprovalLeftOut): LeftOutOfApproval = LeftOutOfApproval(
        request = from.request(),
        code = all.wire.vaultCode(from.code(inApprovalLeftOutCode)),
    )

    fun inApprovalOpenedText(from: FlatInApprovalOpenedText): OpenedTextOfApproval = OpenedTextOfApproval(
        number = TextIdOfApproval(from.number()),
        paragraphs = list(from.paragraphsLength()) { inApprovalParagraph(from.paragraphs(inApprovalOpenedTextParagraphs, it)) },
    )

    fun inApprovalPathStep(from: FlatInApprovalPathStep): PathStepOfApproval = PathStepOfApproval(
        parts = list(from.partsLength()) { inApprovalPart(from.parts(inApprovalPathStepParts, it)) },
    )
}
