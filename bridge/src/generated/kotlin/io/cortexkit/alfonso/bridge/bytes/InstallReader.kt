// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InApprovalPale as FlatInApprovalPale
import io.cortexkit.alfonso.bridge.flat.InApprovalParagraph as FlatInApprovalParagraph
import io.cortexkit.alfonso.bridge.flat.InApprovalRows as FlatInApprovalRows
import io.cortexkit.alfonso.bridge.flat.InApprovalSignedLine as FlatInApprovalSignedLine
import io.cortexkit.alfonso.bridge.flat.InApprovalTicksAllow as FlatInApprovalTicksAllow
import io.cortexkit.alfonso.bridge.flat.InInstallAccessBox as FlatInInstallAccessBox
import io.cortexkit.alfonso.bridge.flat.InInstallAccessChange as FlatInInstallAccessChange
import io.cortexkit.alfonso.bridge.flat.InInstallAccessOperation as FlatInInstallAccessOperation
import io.cortexkit.alfonso.bridge.flat.InInstallArchive as FlatInInstallArchive
import io.cortexkit.alfonso.bridge.flat.InInstallAsked as FlatInInstallAsked
import io.cortexkit.alfonso.bridge.flat.InInstallChanged as FlatInInstallChanged
import io.cortexkit.alfonso.bridge.flat.InInstallChangedVariant as FlatInInstallChangedVariant
import io.cortexkit.alfonso.bridge.flat.InInstallChangelog as FlatInInstallChangelog
import io.cortexkit.alfonso.bridge.flat.InInstallChangelogEntry as FlatInInstallChangelogEntry
import io.cortexkit.alfonso.bridge.flat.InInstallChanges as FlatInInstallChanges
import io.cortexkit.alfonso.bridge.flat.InInstallChoice as FlatInInstallChoice
import io.cortexkit.alfonso.bridge.flat.InInstallChoiceKind as FlatInInstallChoiceKind
import io.cortexkit.alfonso.bridge.flat.InInstallChoiceKindVariant as FlatInInstallChoiceKindVariant
import io.cortexkit.alfonso.bridge.flat.InInstallChoices as FlatInInstallChoices
import io.cortexkit.alfonso.bridge.flat.InInstallChoosing as FlatInInstallChoosing
import io.cortexkit.alfonso.bridge.flat.InInstallComparison as FlatInInstallComparison
import io.cortexkit.alfonso.bridge.flat.InInstallComputer as FlatInInstallComputer
import io.cortexkit.alfonso.bridge.flat.InInstallContent as FlatInInstallContent
import io.cortexkit.alfonso.bridge.flat.InInstallContentVariant as FlatInInstallContentVariant
import io.cortexkit.alfonso.bridge.flat.InInstallDifference as FlatInInstallDifference
import io.cortexkit.alfonso.bridge.flat.InInstallEnd as FlatInInstallEnd
import io.cortexkit.alfonso.bridge.flat.InInstallEndVariant as FlatInInstallEndVariant
import io.cortexkit.alfonso.bridge.flat.InInstallFailure as FlatInInstallFailure
import io.cortexkit.alfonso.bridge.flat.InInstallFailureVariant as FlatInInstallFailureVariant
import io.cortexkit.alfonso.bridge.flat.InInstallFileChange as FlatInInstallFileChange
import io.cortexkit.alfonso.bridge.flat.InInstallFileState as FlatInInstallFileState
import io.cortexkit.alfonso.bridge.flat.InInstallFiles as FlatInInstallFiles
import io.cortexkit.alfonso.bridge.flat.InInstallFlaw as FlatInInstallFlaw
import io.cortexkit.alfonso.bridge.flat.InInstallFlow as FlatInInstallFlow
import io.cortexkit.alfonso.bridge.flat.InInstallFlowUpdate as FlatInInstallFlowUpdate
import io.cortexkit.alfonso.bridge.flat.InInstallFrom as FlatInInstallFrom
import io.cortexkit.alfonso.bridge.flat.InInstallFromVariant as FlatInInstallFromVariant
import io.cortexkit.alfonso.bridge.flat.InInstallHere as FlatInInstallHere
import io.cortexkit.alfonso.bridge.flat.InInstallHereVariant as FlatInInstallHereVariant
import io.cortexkit.alfonso.bridge.flat.InInstallLine as FlatInInstallLine
import io.cortexkit.alfonso.bridge.flat.InInstallLineVariant as FlatInInstallLineVariant
import io.cortexkit.alfonso.bridge.flat.InInstallMore as FlatInInstallMore
import io.cortexkit.alfonso.bridge.flat.InInstallMoreVariant as FlatInInstallMoreVariant
import io.cortexkit.alfonso.bridge.flat.InInstallNeed as FlatInInstallNeed
import io.cortexkit.alfonso.bridge.flat.InInstallNeededBy as FlatInInstallNeededBy
import io.cortexkit.alfonso.bridge.flat.InInstallNoYes as FlatInInstallNoYes
import io.cortexkit.alfonso.bridge.flat.InInstallNoYesVariant as FlatInInstallNoYesVariant
import io.cortexkit.alfonso.bridge.flat.InInstallNotChecked as FlatInInstallNotChecked
import io.cortexkit.alfonso.bridge.flat.InInstallPackage as FlatInInstallPackage
import io.cortexkit.alfonso.bridge.flat.InInstallPackageKind as FlatInInstallPackageKind
import io.cortexkit.alfonso.bridge.flat.InInstallPackageKindVariant as FlatInInstallPackageKindVariant
import io.cortexkit.alfonso.bridge.flat.InInstallPage as FlatInInstallPage
import io.cortexkit.alfonso.bridge.flat.InInstallPermissions as FlatInInstallPermissions
import io.cortexkit.alfonso.bridge.flat.InInstallPlugin as FlatInInstallPlugin
import io.cortexkit.alfonso.bridge.flat.InInstallPluginAction as FlatInInstallPluginAction
import io.cortexkit.alfonso.bridge.flat.InInstallPluginRow as FlatInInstallPluginRow
import io.cortexkit.alfonso.bridge.flat.InInstallPluginRowVariant as FlatInInstallPluginRowVariant
import io.cortexkit.alfonso.bridge.flat.InInstallPluginUpdate as FlatInInstallPluginUpdate
import io.cortexkit.alfonso.bridge.flat.InInstallProposal as FlatInInstallProposal
import io.cortexkit.alfonso.bridge.flat.InInstallProse as FlatInInstallProse
import io.cortexkit.alfonso.bridge.flat.InInstallRecipient as FlatInInstallRecipient
import io.cortexkit.alfonso.bridge.flat.InInstallRecipientVariant as FlatInInstallRecipientVariant
import io.cortexkit.alfonso.bridge.flat.InInstallRefusal as FlatInInstallRefusal
import io.cortexkit.alfonso.bridge.flat.InInstallRefusalVariant as FlatInInstallRefusalVariant
import io.cortexkit.alfonso.bridge.flat.InInstallReview as FlatInInstallReview
import io.cortexkit.alfonso.bridge.flat.InInstallRisk as FlatInInstallRisk
import io.cortexkit.alfonso.bridge.flat.InInstallRiskVariant as FlatInInstallRiskVariant
import io.cortexkit.alfonso.bridge.flat.InInstallRow as FlatInInstallRow
import io.cortexkit.alfonso.bridge.flat.InInstallSaved as FlatInInstallSaved
import io.cortexkit.alfonso.bridge.flat.InInstallScope as FlatInInstallScope
import io.cortexkit.alfonso.bridge.flat.InInstallScopeRow as FlatInInstallScopeRow
import io.cortexkit.alfonso.bridge.flat.InInstallSection as FlatInInstallSection
import io.cortexkit.alfonso.bridge.flat.InInstallService as FlatInInstallService
import io.cortexkit.alfonso.bridge.flat.InInstallSignIn as FlatInInstallSignIn
import io.cortexkit.alfonso.bridge.flat.InInstallSource as FlatInInstallSource
import io.cortexkit.alfonso.bridge.flat.InInstallState as FlatInInstallState
import io.cortexkit.alfonso.bridge.flat.InInstallStateVariant as FlatInInstallStateVariant
import io.cortexkit.alfonso.bridge.flat.InInstallStatus as FlatInInstallStatus
import io.cortexkit.alfonso.bridge.flat.InInstallStatusVariant as FlatInInstallStatusVariant
import io.cortexkit.alfonso.bridge.flat.InInstallSubject as FlatInInstallSubject
import io.cortexkit.alfonso.bridge.flat.InInstallText as FlatInInstallText
import io.cortexkit.alfonso.bridge.flat.InInstallTextContent as FlatInInstallTextContent
import io.cortexkit.alfonso.bridge.flat.InInstallTextContentVariant as FlatInInstallTextContentVariant
import io.cortexkit.alfonso.bridge.flat.InInstallTextOf as FlatInInstallTextOf
import io.cortexkit.alfonso.bridge.flat.InInstallTextOfVariant as FlatInInstallTextOfVariant
import io.cortexkit.alfonso.bridge.flat.InInstallTextPage as FlatInInstallTextPage
import io.cortexkit.alfonso.bridge.flat.InInstallTextState as FlatInInstallTextState
import io.cortexkit.alfonso.bridge.flat.InInstallTextStateVariant as FlatInInstallTextStateVariant
import io.cortexkit.alfonso.bridge.flat.InInstallTools as FlatInInstallTools
import io.cortexkit.alfonso.bridge.flat.InInstallToolsVariant as FlatInInstallToolsVariant
import io.cortexkit.alfonso.bridge.flat.InInstallUnderWay as FlatInInstallUnderWay
import io.cortexkit.alfonso.bridge.flat.InInstallUpdate as FlatInInstallUpdate
import io.cortexkit.alfonso.bridge.flat.InInstallUsedBy as FlatInInstallUsedBy
import io.cortexkit.alfonso.bridge.flat.InInstallUser as FlatInInstallUser
import io.cortexkit.alfonso.bridge.flat.InInstallWhat as FlatInInstallWhat
import io.cortexkit.alfonso.bridge.flat.InInstallWhatVariant as FlatInInstallWhatVariant
import io.cortexkit.alfonso.bridge.flat.InInstallWrong as FlatInInstallWrong
import io.cortexkit.alfonso.bridge.flat.InInstallWrongVariant as FlatInInstallWrongVariant
import io.cortexkit.alfonso.bridge.flat.PairOfInInstallComputerAndInInstallHere as FlatPairOfInInstallComputerAndInInstallHere
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndText as FlatPairOfTextAndText
import io.cortexkit.alfonso.bridge.install.AccessBox as AccessBoxOfInstall
import io.cortexkit.alfonso.bridge.install.AccessChange as AccessChangeOfInstall
import io.cortexkit.alfonso.bridge.install.AccessOperation as AccessOperationOfInstall
import io.cortexkit.alfonso.bridge.install.Archive as ArchiveOfInstall
import io.cortexkit.alfonso.bridge.install.Asked as AskedOfInstall
import io.cortexkit.alfonso.bridge.install.Aspect as AspectOfInstall
import io.cortexkit.alfonso.bridge.install.Changed as ChangedOfInstall
import io.cortexkit.alfonso.bridge.install.Changelog as ChangelogOfInstall
import io.cortexkit.alfonso.bridge.install.ChangelogEntry as ChangelogEntryOfInstall
import io.cortexkit.alfonso.bridge.install.Changes as ChangesOfInstall
import io.cortexkit.alfonso.bridge.install.Choice as ChoiceOfInstall
import io.cortexkit.alfonso.bridge.install.ChoiceKind as ChoiceKindOfInstall
import io.cortexkit.alfonso.bridge.install.Choices as ChoicesOfInstall
import io.cortexkit.alfonso.bridge.install.ChoicesVersion as ChoicesVersionOfInstall
import io.cortexkit.alfonso.bridge.install.Choosing as ChoosingOfInstall
import io.cortexkit.alfonso.bridge.install.Comparison as ComparisonOfInstall
import io.cortexkit.alfonso.bridge.install.Computer as ComputerOfInstall
import io.cortexkit.alfonso.bridge.install.Content as ContentOfInstall
import io.cortexkit.alfonso.bridge.install.Difference as DifferenceOfInstall
import io.cortexkit.alfonso.bridge.install.End as EndOfInstall
import io.cortexkit.alfonso.bridge.install.Failure as FailureOfInstall
import io.cortexkit.alfonso.bridge.install.FileChange as FileChangeOfInstall
import io.cortexkit.alfonso.bridge.install.FileState as FileStateOfInstall
import io.cortexkit.alfonso.bridge.install.Files as FilesOfInstall
import io.cortexkit.alfonso.bridge.install.Flaw as FlawOfInstall
import io.cortexkit.alfonso.bridge.install.Flow as FlowOfInstall
import io.cortexkit.alfonso.bridge.install.FlowUpdate as FlowUpdateOfInstall
import io.cortexkit.alfonso.bridge.install.FlowUpdateWhy as FlowUpdateWhyOfInstall
import io.cortexkit.alfonso.bridge.install.From as FromOfInstall
import io.cortexkit.alfonso.bridge.install.Here as HereOfInstall
import io.cortexkit.alfonso.bridge.install.Line as LineOfInstall
import io.cortexkit.alfonso.bridge.install.Mark as MarkOfInstall
import io.cortexkit.alfonso.bridge.install.More as MoreOfInstall
import io.cortexkit.alfonso.bridge.install.Need as NeedOfInstall
import io.cortexkit.alfonso.bridge.install.NeededBy as NeededByOfInstall
import io.cortexkit.alfonso.bridge.install.NoYes as NoYesOfInstall
import io.cortexkit.alfonso.bridge.install.NotChecked as NotCheckedOfInstall
import io.cortexkit.alfonso.bridge.install.NotSent as NotSentOfInstall
import io.cortexkit.alfonso.bridge.install.Package as PackageOfInstall
import io.cortexkit.alfonso.bridge.install.PackageKind as PackageKindOfInstall
import io.cortexkit.alfonso.bridge.install.Page as PageOfInstall
import io.cortexkit.alfonso.bridge.install.Permissions as PermissionsOfInstall
import io.cortexkit.alfonso.bridge.install.Plugin as PluginOfInstall
import io.cortexkit.alfonso.bridge.install.PluginAction as PluginActionOfInstall
import io.cortexkit.alfonso.bridge.install.PluginRow as PluginRowOfInstall
import io.cortexkit.alfonso.bridge.install.PluginUpdate as PluginUpdateOfInstall
import io.cortexkit.alfonso.bridge.install.Proposal as ProposalOfInstall
import io.cortexkit.alfonso.bridge.install.Prose as ProseOfInstall
import io.cortexkit.alfonso.bridge.install.Recipient as RecipientOfInstall
import io.cortexkit.alfonso.bridge.install.Refusal as RefusalOfInstall
import io.cortexkit.alfonso.bridge.install.Review as ReviewOfInstall
import io.cortexkit.alfonso.bridge.install.Risk as RiskOfInstall
import io.cortexkit.alfonso.bridge.install.Row as RowOfInstall
import io.cortexkit.alfonso.bridge.install.Saved as SavedOfInstall
import io.cortexkit.alfonso.bridge.install.Scope as ScopeOfInstall
import io.cortexkit.alfonso.bridge.install.ScopeRow as ScopeRowOfInstall
import io.cortexkit.alfonso.bridge.install.Section as SectionOfInstall
import io.cortexkit.alfonso.bridge.install.Service as ServiceOfInstall
import io.cortexkit.alfonso.bridge.install.SignIn as SignInOfInstall
import io.cortexkit.alfonso.bridge.install.Source as SourceOfInstall
import io.cortexkit.alfonso.bridge.install.State as StateOfInstall
import io.cortexkit.alfonso.bridge.install.Status as StatusOfInstall
import io.cortexkit.alfonso.bridge.install.Subject as SubjectOfInstall
import io.cortexkit.alfonso.bridge.install.Text as TextOfInstall
import io.cortexkit.alfonso.bridge.install.TextContent as TextContentOfInstall
import io.cortexkit.alfonso.bridge.install.TextId as TextIdOfInstall
import io.cortexkit.alfonso.bridge.install.TextOf as TextOfOfInstall
import io.cortexkit.alfonso.bridge.install.TextPage as TextPageOfInstall
import io.cortexkit.alfonso.bridge.install.TextState as TextStateOfInstall
import io.cortexkit.alfonso.bridge.install.Tools as ToolsOfInstall
import io.cortexkit.alfonso.bridge.install.UnderWay as UnderWayOfInstall
import io.cortexkit.alfonso.bridge.install.Update as UpdateOfInstall
import io.cortexkit.alfonso.bridge.install.UsedBy as UsedByOfInstall
import io.cortexkit.alfonso.bridge.install.User as UserOfInstall
import io.cortexkit.alfonso.bridge.install.Version as VersionOfInstall
import io.cortexkit.alfonso.bridge.install.What as WhatOfInstall
import io.cortexkit.alfonso.bridge.install.Wrong as WrongOfInstall

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class InstallReader(private val all: DownReader) {
    private val inInstallAccessBoxMore = FlatInInstallMore()
    private val inInstallAccessBoxTitle = FlatInInstallProse()
    private val inInstallAccessChangeMore = FlatInInstallMore()
    private val inInstallAccessOperationText = FlatInInstallProse()
    private val inInstallAskedKind = FlatInInstallPackageKind()
    private val inInstallAskedWhat = FlatInInstallWhat()
    private val inInstallChangelogEntries = FlatInInstallChangelogEntry()
    private val inInstallChangelogEntryChanges = FlatInInstallProse()
    private val inInstallChangesBefore = FlatInInstallReview()
    private val inInstallChangesPackages = FlatInInstallDifference()
    private val inInstallChoicesKind = FlatInInstallChoiceKind()
    private val inInstallChoicesNote = FlatInInstallProse()
    private val inInstallChoicesOptions = FlatInInstallChoice()
    private val inInstallChoicesPackages = FlatPairOfTextAndText()
    private val inInstallComparisonFiles = FlatInInstallFileChange()
    private val inInstallComparisonUsedBy = FlatInInstallUsedBy()
    private val inInstallContentFlowsFlows = FlatInInstallFlow()
    private val inInstallContentPluginsPlugins = FlatInInstallPlugin()
    private val inInstallContentTextPackages = FlatPairOfTextAndText()
    private val inInstallContentTextText = FlatInInstallProse()
    private val inInstallFailureRefusedRefusal = FlatInInstallRefusal()
    private val inInstallFileChangeAfter = FlatInInstallFileState()
    private val inInstallFileChangeBefore = FlatInInstallFileState()
    private val inInstallFileChangeChange = FlatInInstallChanged()
    private val inInstallFileChangeLines = FlatInInstallProse()
    private val inInstallFilesAfter = FlatInInstallArchive()
    private val inInstallFilesBefore = FlatInInstallArchive()
    private val inInstallFlawWrong = FlatInInstallWrong()
    private val inInstallFlowExplanation = FlatInInstallProse()
    private val inInstallFlowMore = FlatPairOfTextAndText()
    private val inInstallFlowPurpose = FlatInInstallProse()
    private val inInstallFlowRuns = FlatInInstallProse()
    private val inInstallFlowSource = FlatInInstallSource()
    private val inInstallFlowTitle = FlatInInstallProse()
    private val inInstallFlowUpdate = FlatInInstallFlowUpdate()
    private val inInstallFlowUpdateAccess = FlatInInstallAccessChange()
    private val inInstallFlowUpdateChanges = FlatInInstallProse()
    private val inInstallFlowUpdateRows = FlatInInstallRow()
    private val inInstallFlowWarnings = FlatInInstallProse()
    private val inInstallLineSignedLine = FlatInApprovalSignedLine()
    private val inInstallMoreBreakThroughRecipient = FlatInInstallRecipient()
    private val inInstallMoreClaimRecipient = FlatInInstallRecipient()
    private val inInstallMoreDelegateAddedOperation = FlatInInstallAccessOperation()
    private val inInstallMoreFactsAboutRecipient = FlatInInstallRecipient()
    private val inInstallMoreModelSpendText = FlatInInstallProse()
    private val inInstallMoreOperationAddedOperation = FlatInInstallAccessOperation()
    private val inInstallMoreOperationMutatesOperation = FlatInInstallAccessOperation()
    private val inInstallMoreOperationSpendsOperation = FlatInInstallAccessOperation()
    private val inInstallNoYesCannotSignPale = FlatInApprovalPale()
    private val inInstallPackageChangelog = FlatInInstallChangelog()
    private val inInstallPackageFrom = FlatInInstallFrom()
    private val inInstallPackageKind = FlatInInstallPackageKind()
    private val inInstallPackageStatus = FlatInInstallStatus()
    private val inInstallPackageSummary = FlatInInstallProse()
    private val inInstallPageAccess = FlatInInstallAccessBox()
    private val inInstallPageAsked = FlatInInstallAsked()
    private val inInstallPageChanged = FlatInInstallChanges()
    private val inInstallPageChoosing = FlatInInstallChoosing()
    private val inInstallPageComputer = FlatInInstallComputer()
    private val inInstallPageEnd = FlatInInstallEnd()
    private val inInstallPageLine = FlatInInstallLine()
    private val inInstallPageNoYes = FlatInInstallNoYes()
    private val inInstallPagePermissions = FlatInInstallPermissions()
    private val inInstallPageReview = FlatInInstallReview()
    private val inInstallPageRows = FlatInApprovalRows()
    private val inInstallPageState = FlatInInstallState()
    private val inInstallPageText = FlatInInstallTextPage()
    private val inInstallPageTicksAllow = FlatInApprovalTicksAllow()
    private val inInstallPluginActionRisk = FlatInInstallRisk()
    private val inInstallPluginNeeds = FlatInInstallNeed()
    private val inInstallPluginRowActionActionAfter = FlatInInstallPluginAction()
    private val inInstallPluginRowActionActionBefore = FlatInInstallPluginAction()
    private val inInstallPluginRowActionChange = FlatInInstallChanged()
    private val inInstallPluginRowServiceAddedService = FlatInInstallService()
    private val inInstallPluginRowServiceRemovedService = FlatInInstallService()
    private val inInstallPluginRowSignInSignInAfter = FlatInInstallNeed()
    private val inInstallPluginRowSignInSignInBefore = FlatInInstallNeed()
    private val inInstallPluginScopes = FlatInInstallScopeRow()
    private val inInstallPluginService = FlatInInstallService()
    private val inInstallPluginUpdate = FlatInInstallPluginUpdate()
    private val inInstallPluginUpdateRows = FlatInInstallPluginRow()
    private val inInstallPluginWarnings = FlatInInstallProse()
    private val inInstallProseParagraphs = FlatInApprovalParagraph()
    private val inInstallRefusalIncompletePackages = FlatInInstallNotChecked()
    private val inInstallRefusalTooLargeTooLargePackages = FlatPairOfTextAndText()
    private val inInstallReviewChoices = FlatInInstallChoices()
    private val inInstallReviewFlaws = FlatInInstallFlaw()
    private val inInstallReviewNotChecked = FlatInInstallNotChecked()
    private val inInstallReviewPackages = FlatInInstallPackage()
    private val inInstallReviewProposal = FlatInInstallProposal()
    private val inInstallReviewSections = FlatInInstallSection()
    private val inInstallReviewSignIns = FlatInInstallSignIn()
    private val inInstallReviewSubject = FlatInInstallSubject()
    private val inInstallReviewUpdate = FlatInInstallUpdate()
    private val inInstallRowChange = FlatInInstallChanged()
    private val inInstallSavedComputers = FlatPairOfInInstallComputerAndInInstallHere()
    private val inInstallScopeRowScope = FlatInInstallScope()
    private val inInstallSectionContent = FlatInInstallContent()
    private val inInstallServiceScopes = FlatInInstallScope()
    private val inInstallServiceTools = FlatInInstallTools()
    private val inInstallSignInNeed = FlatInInstallNeed()
    private val inInstallSignInNeededBy = FlatInInstallNeededBy()
    private val inInstallStateFailedFailure = FlatInInstallFailure()
    private val inInstallStateRefusedRefusal = FlatInInstallRefusal()
    private val inInstallStateSavedSaved = FlatInInstallSaved()
    private val inInstallSubjectKind = FlatInInstallPackageKind()
    private val inInstallSubjectSummary = FlatInInstallProse()
    private val inInstallTextContent = FlatInInstallTextContent()
    private val inInstallTextContentFilesComparison = FlatInInstallComparison()
    private val inInstallTextContentSourceText = FlatInInstallProse()
    private val inInstallTextOf = FlatInInstallTextOf()
    private val inInstallTextPageOf = FlatInInstallTextOf()
    private val inInstallTextPageState = FlatInInstallTextState()
    private val inInstallUnderWayAsked = FlatInInstallAsked()
    private val inInstallUnderWayState = FlatInInstallState()
    private val inInstallUpdateFiles = FlatInInstallFiles()
    private val inInstallUpdateUsedBy = FlatInInstallUsedBy()
    private val inInstallUsedByUsers = FlatInInstallUser()
    private val pairOfInInstallComputerAndInInstallHereFirst = FlatInInstallComputer()
    private val pairOfInInstallComputerAndInInstallHereSecond = FlatInInstallHere()

    fun inInstallProse(from: FlatInInstallProse): ProseOfInstall = ProseOfInstall(
        paragraphs = list(from.paragraphsLength()) { all.approval.inApprovalParagraph(from.paragraphs(inInstallProseParagraphs, it)) },
    )

    fun inInstallAsked(from: FlatInInstallAsked): AskedOfInstall = AskedOfInstall(
        computer = from.computer(),
        what = inInstallWhat(from.what(inInstallAskedWhat)),
        kind = inInstallPackageKind(from.kind(inInstallAskedKind)),
        name = from.name(),
        version = from.version(),
        content = from.content(),
        title = from.title(),
    )

    fun inInstallWhat(from: FlatInInstallWhat): WhatOfInstall = when (val variant = from.variant()) {
        FlatInInstallWhatVariant.Add -> WhatOfInstall.Add
        FlatInInstallWhatVariant.Update -> WhatOfInstall.Update(from = from.from())
        FlatInInstallWhatVariant.ApproveHere -> WhatOfInstall.ApproveHere
        else -> throw BadBytes("WhatOfInstall $variant")
    }

    fun inInstallPackageKind(from: FlatInInstallPackageKind): PackageKindOfInstall = when (val variant = from.variant()) {
        FlatInInstallPackageKindVariant.Skill -> PackageKindOfInstall.Skill
        FlatInInstallPackageKindVariant.Persona -> PackageKindOfInstall.Persona
        FlatInInstallPackageKindVariant.Ability -> PackageKindOfInstall.Ability
        FlatInInstallPackageKindVariant.Flow -> PackageKindOfInstall.Flow
        FlatInInstallPackageKindVariant.Plugin -> PackageKindOfInstall.Plugin
        FlatInInstallPackageKindVariant.MemoryPack -> PackageKindOfInstall.MemoryPack
        FlatInInstallPackageKindVariant.Other -> PackageKindOfInstall.Other(word = from.word())
        else -> throw BadBytes("PackageKindOfInstall $variant")
    }

    fun inInstallUnderWay(from: FlatInInstallUnderWay): UnderWayOfInstall = UnderWayOfInstall(
        asked = inInstallAsked(from.asked(inInstallUnderWayAsked)),
        state = inInstallState(from.state(inInstallUnderWayState)),
        isInstalling = from.isInstalling(),
    )

    fun inInstallState(from: FlatInInstallState): StateOfInstall = when (val variant = from.variant()) {
        FlatInInstallStateVariant.Checking -> StateOfInstall.Checking
        FlatInInstallStateVariant.Reviewing -> StateOfInstall.Reviewing
        FlatInInstallStateVariant.Signing -> StateOfInstall.Signing
        FlatInInstallStateVariant.Failed -> StateOfInstall.Failed(failure = inInstallFailure(from.failure(inInstallStateFailedFailure)))
        FlatInInstallStateVariant.Saving -> StateOfInstall.Saving
        FlatInInstallStateVariant.NoReply -> StateOfInstall.NoReply(isAsking = from.isAsking())
        FlatInInstallStateVariant.NeverArrived -> StateOfInstall.NeverArrived
        FlatInInstallStateVariant.Saved -> StateOfInstall.Saved(saved = inInstallSaved(from.saved(inInstallStateSavedSaved)))
        FlatInInstallStateVariant.Refused -> StateOfInstall.Refused(
            refusal = inInstallRefusal(from.refusal(inInstallStateRefusedRefusal)),
        )
        FlatInInstallStateVariant.NotSent -> StateOfInstall.NotSent(notSent = inInstallNotSent(from.notSent()))
        else -> throw BadBytes("StateOfInstall $variant")
    }

    fun inInstallFailure(from: FlatInInstallFailure): FailureOfInstall = when (val variant = from.variant()) {
        FlatInInstallFailureVariant.NoAnswer -> FailureOfInstall.NoAnswer
        FlatInInstallFailureVariant.NotReadable -> FailureOfInstall.NotReadable
        FlatInInstallFailureVariant.OldReview -> FailureOfInstall.OldReview
        FlatInInstallFailureVariant.FileMismatch -> FailureOfInstall.FileMismatch(`package` = from.packageIt())
        FlatInInstallFailureVariant.Refused -> FailureOfInstall.Refused(
            refusal = inInstallRefusal(from.refusal(inInstallFailureRefusedRefusal)),
        )
        else -> throw BadBytes("FailureOfInstall $variant")
    }

    fun inInstallRefusal(from: FlatInInstallRefusal): RefusalOfInstall = when (val variant = from.variant()) {
        FlatInInstallRefusalVariant.Changed -> RefusalOfInstall.Changed
        FlatInInstallRefusalVariant.Replaced -> RefusalOfInstall.Replaced
        FlatInInstallRefusalVariant.Expired -> RefusalOfInstall.Expired
        FlatInInstallRefusalVariant.NotThere -> RefusalOfInstall.NotThere
        FlatInInstallRefusalVariant.Incomplete -> RefusalOfInstall.Incomplete(
            packages = list(from.packagesLength()) { inInstallNotChecked(from.packages(inInstallRefusalIncompletePackages, it)) },
        )
        FlatInInstallRefusalVariant.ForAProposal -> RefusalOfInstall.ForAProposal
        FlatInInstallRefusalVariant.Declined -> RefusalOfInstall.Declined
        FlatInInstallRefusalVariant.NobodyToAsk -> RefusalOfInstall.NobodyToAsk(reason = from.reason())
        FlatInInstallRefusalVariant.NotNeeded -> RefusalOfInstall.NotNeeded
        FlatInInstallRefusalVariant.WrongChoice -> RefusalOfInstall.WrongChoice(list = from.list())
        FlatInInstallRefusalVariant.OtherPermissions -> RefusalOfInstall.OtherPermissions
        FlatInInstallRefusalVariant.Applying -> RefusalOfInstall.Applying
        FlatInInstallRefusalVariant.KeyWasUsed -> RefusalOfInstall.KeyWasUsed
        FlatInInstallRefusalVariant.TooLarge -> RefusalOfInstall.TooLarge(
            packages = list(from.tooLargePackagesLength()) { pairOfTextAndText(from.tooLargePackages(inInstallRefusalTooLargeTooLargePackages, it)) },
        )
        FlatInInstallRefusalVariant.ModuleSilent -> RefusalOfInstall.ModuleSilent(module = from.module())
        FlatInInstallRefusalVariant.ModuleRefused -> RefusalOfInstall.ModuleRefused(
            module = from.module(),
            packages = list(from.moduleRefusedPackagesLength()) { from.moduleRefusedPackages(it) },
        )
        FlatInInstallRefusalVariant.ModuleBroken -> RefusalOfInstall.ModuleBroken(module = from.module(), `package` = from.packageIt())
        FlatInInstallRefusalVariant.HeldByAnother -> RefusalOfInstall.HeldByAnother(
            `package` = from.packageIt(),
            by = list(from.byLength()) { from.by(it) },
        )
        FlatInInstallRefusalVariant.NeedsNewerApp -> RefusalOfInstall.NeedsNewerApp(feature = from.feature())
        FlatInInstallRefusalVariant.NotAllowed -> RefusalOfInstall.NotAllowed
        FlatInInstallRefusalVariant.Other -> RefusalOfInstall.Other(word = from.word())
        else -> throw BadBytes("RefusalOfInstall $variant")
    }

    fun inInstallNotChecked(from: FlatInInstallNotChecked): NotCheckedOfInstall = NotCheckedOfInstall(
        `package` = from.packageIt(),
        version = from.version(),
        module = from.module(),
        code = from.code(),
    )

    fun inInstallSaved(from: FlatInInstallSaved): SavedOfInstall = SavedOfInstall(
        version = from.version(),
        computers = list(from.computersLength()) { pairOfInInstallComputerAndInInstallHere(from.computers(inInstallSavedComputers, it)) },
    )

    fun inInstallComputer(from: FlatInInstallComputer): ComputerOfInstall = ComputerOfInstall(
        id = from.id(),
        name = from.name(),
        sharesItsName = from.sharesItsName(),
    )

    fun inInstallHere(from: FlatInInstallHere): HereOfInstall = when (val variant = from.variant()) {
        FlatInInstallHereVariant.Ready -> HereOfInstall.Ready
        FlatInInstallHereVariant.Waiting -> HereOfInstall.Waiting(modules = list(from.modulesLength()) { from.modules(it) })
        FlatInInstallHereVariant.NeedsApproval -> HereOfInstall.NeedsApproval
        FlatInInstallHereVariant.NotAvailable -> HereOfInstall.NotAvailable
        FlatInInstallHereVariant.NotKnown -> HereOfInstall.NotKnown
        FlatInInstallHereVariant.Offline -> HereOfInstall.Offline
        else -> throw BadBytes("HereOfInstall $variant")
    }

    fun inInstallNotSent(number: Int): NotSentOfInstall = NotSentOfInstall.entries[number]

    fun inInstallPage(from: FlatInInstallPage, last: PageOfInstall? = null): PageOfInstall = PageOfInstall(
        asked = inInstallAsked(from.asked(inInstallPageAsked)),
        computer = inInstallComputer(from.computer(inInstallPageComputer)),
        version = VersionOfInstall(from.version()),
        choices = ChoicesVersionOfInstall(from.choices()),
        state = inInstallState(from.state(inInstallPageState)),
        review = if (from.reviewSame()) before(last).review else from.review(inInstallPageReview)?.let { inInstallReview(it) },
        changed = from.changed(inInstallPageChanged)?.let { inInstallChanges(it, last?.changed) },
        choosing = list(from.choosingLength()) { inInstallChoosing(from.choosing(inInstallPageChoosing, it)) },
        choicesAreFixed = from.choicesAreFixed(),
        access = list(from.accessLength()) { inInstallAccessBox(from.access(inInstallPageAccess, it)) },
        ticksAllow = from.ticksAllow(inInstallPageTicksAllow)?.let { all.approval.inApprovalTicksAllow(it, last?.ticksAllow) },
        permissions = from.permissions(inInstallPagePermissions)?.let { inInstallPermissions(it) },
        rows = from.rows(inInstallPageRows)?.let { all.approval.inApprovalRows(it) },
        asksTwice = from.asksTwice(),
        end = from.end(inInstallPageEnd)?.let { inInstallEnd(it) },
        noYes = from.noYes(inInstallPageNoYes)?.let { inInstallNoYes(it) },
        canSayYes = from.canSayYes(),
        waitsForTheEnd = from.waitsForTheEnd(),
        yesReadyAt = from.yesReadyAt(),
        readyAt = from.readyAt(),
        text = from.text(inInstallPageText)?.let { inInstallTextPage(it) },
        canCheckAgain = from.canCheckAgain(),
        line = from.line(inInstallPageLine)?.let { inInstallLine(it) },
    )

    fun inInstallReview(from: FlatInInstallReview): ReviewOfInstall = ReviewOfInstall(
        id = from.id(),
        digest = from.digest(),
        subject = inInstallSubject(from.subject(inInstallReviewSubject)),
        proposal = from.proposal(inInstallReviewProposal)?.let { inInstallProposal(it) },
        isComplete = from.isComplete(),
        notChecked = list(from.notCheckedLength()) { inInstallNotChecked(from.notChecked(inInstallReviewNotChecked, it)) },
        packages = list(from.packagesLength()) { inInstallPackage(from.packages(inInstallReviewPackages, it)) },
        sections = list(from.sectionsLength()) { inInstallSection(from.sections(inInstallReviewSections, it)) },
        signIns = list(from.signInsLength()) { inInstallSignIn(from.signIns(inInstallReviewSignIns, it)) },
        choices = list(from.choicesLength()) { inInstallChoices(from.choices(inInstallReviewChoices, it)) },
        update = from.update(inInstallReviewUpdate)?.let { inInstallUpdate(it) },
        flaws = list(from.flawsLength()) { inInstallFlaw(from.flaws(inInstallReviewFlaws, it)) },
    )

    fun inInstallSubject(from: FlatInInstallSubject): SubjectOfInstall = SubjectOfInstall(
        kind = inInstallPackageKind(from.kind(inInstallSubjectKind)),
        name = from.name(),
        version = from.version(),
        title = from.title(),
        summary = inInstallProse(from.summary(inInstallSubjectSummary)),
    )

    fun inInstallProposal(from: FlatInInstallProposal): ProposalOfInstall = ProposalOfInstall(
        askedBy = from.askedBy(),
        hires = from.hires(),
    )

    fun inInstallPackage(from: FlatInInstallPackage): PackageOfInstall = PackageOfInstall(
        name = from.name(),
        version = from.version(),
        kind = inInstallPackageKind(from.kind(inInstallPackageKind)),
        status = inInstallStatus(from.status(inInstallPackageStatus)),
        from = inInstallFrom(from.from(inInstallPackageFrom)),
        parents = list(from.parentsLength()) { from.parents(it) },
        summary = inInstallProse(from.summary(inInstallPackageSummary)),
        skills = list(from.skillsLength()) { from.skills(it) },
        needsApprovalHere = from.needsApprovalHere(),
        changelog = from.changelog(inInstallPackageChangelog)?.let { inInstallChangelog(it) },
    )

    fun inInstallStatus(from: FlatInInstallStatus): StatusOfInstall = when (val variant = from.variant()) {
        FlatInInstallStatusVariant.Added -> StatusOfInstall.Added
        FlatInInstallStatusVariant.Present -> StatusOfInstall.Present
        FlatInInstallStatusVariant.Updated -> StatusOfInstall.Updated(from = from.from())
        FlatInInstallStatusVariant.Removed -> StatusOfInstall.Removed
        FlatInInstallStatusVariant.Other -> StatusOfInstall.Other(word = from.word())
        else -> throw BadBytes("StatusOfInstall $variant")
    }

    fun inInstallFrom(from: FlatInInstallFrom): FromOfInstall = when (val variant = from.variant()) {
        FlatInInstallFromVariant.Publisher -> FromOfInstall.Publisher(
            scope = from.scope(),
            fingerprint = from.fingerprint(),
            isCertified = from.isCertified(),
        )
        FlatInInstallFromVariant.GitHub -> FromOfInstall.GitHub(content = from.content())
        else -> throw BadBytes("FromOfInstall $variant")
    }

    fun inInstallChangelog(from: FlatInInstallChangelog): ChangelogOfInstall = ChangelogOfInstall(
        entries = list(from.entriesLength()) { inInstallChangelogEntry(from.entries(inInstallChangelogEntries, it)) },
        earlierAreMissing = from.earlierAreMissing(),
    )

    fun inInstallChangelogEntry(from: FlatInInstallChangelogEntry): ChangelogEntryOfInstall = ChangelogEntryOfInstall(
        version = from.version(),
        changes = list(from.changesLength()) { inInstallProse(from.changes(inInstallChangelogEntryChanges, it)) },
    )

    fun inInstallSection(from: FlatInInstallSection): SectionOfInstall = SectionOfInstall(
        module = from.module(),
        label = from.label(),
        content = inInstallContent(from.content(inInstallSectionContent)),
    )

    fun inInstallContent(from: FlatInInstallContent): ContentOfInstall = when (val variant = from.variant()) {
        FlatInInstallContentVariant.Text -> ContentOfInstall.Text(
            text = inInstallProse(from.text(inInstallContentTextText)),
            packages = list(from.packagesLength()) { pairOfTextAndText(from.packages(inInstallContentTextPackages, it)) },
        )
        FlatInInstallContentVariant.Flows -> ContentOfInstall.Flows(
            flows = list(from.flowsLength()) { inInstallFlow(from.flows(inInstallContentFlowsFlows, it)) },
        )
        FlatInInstallContentVariant.Plugins -> ContentOfInstall.Plugins(
            plugins = list(from.pluginsLength()) { inInstallPlugin(from.plugins(inInstallContentPluginsPlugins, it)) },
        )
        else -> throw BadBytes("ContentOfInstall $variant")
    }

    fun inInstallFlow(from: FlatInInstallFlow): FlowOfInstall = FlowOfInstall(
        `package` = from.packageIt(),
        version = from.version(),
        isPresent = from.isPresent(),
        title = inInstallProse(from.title(inInstallFlowTitle)),
        purpose = inInstallProse(from.purpose(inInstallFlowPurpose)),
        runs = inInstallProse(from.runs(inInstallFlowRuns)),
        explanation = inInstallProse(from.explanation(inInstallFlowExplanation)),
        canRead = list(from.canReadLength()) { from.canRead(it) },
        canChange = list(from.canChangeLength()) { from.canChange(it) },
        warnings = list(from.warningsLength()) { inInstallProse(from.warnings(inInstallFlowWarnings, it)) },
        more = list(from.moreLength()) { pairOfTextAndText(from.more(inInstallFlowMore, it)) },
        source = inInstallSource(from.source(inInstallFlowSource)),
        update = from.update(inInstallFlowUpdate)?.let { inInstallFlowUpdate(it) },
    )

    fun inInstallSource(from: FlatInInstallSource): SourceOfInstall = SourceOfInstall(
        language = from.language(),
        bytes = from.bytes(),
        digest = from.digest(),
    )

    fun inInstallFlowUpdate(from: FlatInInstallFlowUpdate): FlowUpdateOfInstall = FlowUpdateOfInstall(
        from = from.from(),
        changes = from.changes(inInstallFlowUpdateChanges)?.let { inInstallProse(it) },
        rows = list(from.rowsLength()) { inInstallRow(from.rows(inInstallFlowUpdateRows, it)) },
        access = from.access(inInstallFlowUpdateAccess)?.let { inInstallAccessChange(it) },
    )

    fun inInstallRow(from: FlatInInstallRow): RowOfInstall = RowOfInstall(
        label = from.label(),
        change = inInstallChanged(from.change(inInstallRowChange)),
        before = from.before(),
        after = from.after(),
    )

    fun inInstallChanged(from: FlatInInstallChanged): ChangedOfInstall = when (val variant = from.variant()) {
        FlatInInstallChangedVariant.Added -> ChangedOfInstall.Added
        FlatInInstallChangedVariant.Removed -> ChangedOfInstall.Removed
        FlatInInstallChangedVariant.Changed -> ChangedOfInstall.Changed
        FlatInInstallChangedVariant.Other -> ChangedOfInstall.Other(word = from.word())
        else -> throw BadBytes("ChangedOfInstall $variant")
    }

    fun inInstallAccessChange(from: FlatInInstallAccessChange): AccessChangeOfInstall = AccessChangeOfInstall(
        more = list(from.moreLength()) { inInstallMore(from.more(inInstallAccessChangeMore, it)) },
        erasesValues = from.erasesValues(),
    )

    fun inInstallMore(from: FlatInInstallMore): MoreOfInstall = when (val variant = from.variant()) {
        FlatInInstallMoreVariant.OperationAdded -> MoreOfInstall.OperationAdded(
            operation = inInstallAccessOperation(from.operation(inInstallMoreOperationAddedOperation)),
        )
        FlatInInstallMoreVariant.OperationMutates -> MoreOfInstall.OperationMutates(
            operation = inInstallAccessOperation(from.operation(inInstallMoreOperationMutatesOperation)),
        )
        FlatInInstallMoreVariant.ModelSpend -> MoreOfInstall.ModelSpend(
            text = from.text(inInstallMoreModelSpendText)?.let { inInstallProse(it) },
        )
        FlatInInstallMoreVariant.OperationSpends -> MoreOfInstall.OperationSpends(
            operation = inInstallAccessOperation(from.operation(inInstallMoreOperationSpendsOperation)),
        )
        FlatInInstallMoreVariant.DelegateAdded -> MoreOfInstall.DelegateAdded(
            operation = inInstallAccessOperation(from.operation(inInstallMoreDelegateAddedOperation)),
        )
        FlatInInstallMoreVariant.AdditionalBoards -> MoreOfInstall.AdditionalBoards
        FlatInInstallMoreVariant.ReadAdditionalBoards -> MoreOfInstall.ReadAdditionalBoards
        FlatInInstallMoreVariant.AdditionalStatus -> MoreOfInstall.AdditionalStatus
        FlatInInstallMoreVariant.MoreFonsosPerRun -> MoreOfInstall.MoreFonsosPerRun(most = from.most())
        FlatInInstallMoreVariant.DifferentFonso -> MoreOfInstall.DifferentFonso
        FlatInInstallMoreVariant.NewWorkspace -> MoreOfInstall.NewWorkspace
        FlatInInstallMoreVariant.AllWorkspaces -> MoreOfInstall.AllWorkspaces
        FlatInInstallMoreVariant.AdditionalSummaryRecipient -> MoreOfInstall.AdditionalSummaryRecipient
        FlatInInstallMoreVariant.AdditionalRoom -> MoreOfInstall.AdditionalRoom
        FlatInInstallMoreVariant.EndWaits -> MoreOfInstall.EndWaits
        FlatInInstallMoreVariant.WakeForSummary -> MoreOfInstall.WakeForSummary
        FlatInInstallMoreVariant.SummaryWithMessage -> MoreOfInstall.SummaryWithMessage
        FlatInInstallMoreVariant.SilentSummary -> MoreOfInstall.SilentSummary
        FlatInInstallMoreVariant.OwnerNotices -> MoreOfInstall.OwnerNotices
        FlatInInstallMoreVariant.AttentionNotices -> MoreOfInstall.AttentionNotices
        FlatInInstallMoreVariant.BreakThrough -> MoreOfInstall.BreakThrough(
            recipient = inInstallRecipient(from.recipient(inInstallMoreBreakThroughRecipient)),
        )
        FlatInInstallMoreVariant.RoomMentions -> MoreOfInstall.RoomMentions(room = from.room())
        FlatInInstallMoreVariant.ReadFacts -> MoreOfInstall.ReadFacts
        FlatInInstallMoreVariant.FactsAbout -> MoreOfInstall.FactsAbout(
            recipient = inInstallRecipient(from.recipient(inInstallMoreFactsAboutRecipient)),
        )
        FlatInInstallMoreVariant.ReadFactsText -> MoreOfInstall.ReadFactsText
        FlatInInstallMoreVariant.Claim -> MoreOfInstall.Claim(
            recipient = inInstallRecipient(from.recipient(inInstallMoreClaimRecipient)),
            sourceKind = from.sourceKind(),
        )
        FlatInInstallMoreVariant.FolderAdded -> MoreOfInstall.FolderAdded(folder = from.folder())
        FlatInInstallMoreVariant.FolderWider -> MoreOfInstall.FolderWider(folder = from.folder())
        FlatInInstallMoreVariant.FolderWrite -> MoreOfInstall.FolderWrite(folder = from.folder())
        FlatInInstallMoreVariant.SiteAdded -> MoreOfInstall.SiteAdded(host = from.host())
        FlatInInstallMoreVariant.SiteMethod -> MoreOfInstall.SiteMethod(host = from.host(), method = from.method())
        FlatInInstallMoreVariant.KeyAdded -> MoreOfInstall.KeyAdded
        FlatInInstallMoreVariant.KeyWider -> MoreOfInstall.KeyWider
        FlatInInstallMoreVariant.PrivateProvider -> MoreOfInstall.PrivateProvider(provider = from.provider())
        FlatInInstallMoreVariant.SpendingLimitRemoved -> MoreOfInstall.SpendingLimitRemoved
        FlatInInstallMoreVariant.MoreSpendingPerRun -> MoreOfInstall.MoreSpendingPerRun
        FlatInInstallMoreVariant.MoreSpending -> MoreOfInstall.MoreSpending
        FlatInInstallMoreVariant.ShorterSpendingWindow -> MoreOfInstall.ShorterSpendingWindow
        FlatInInstallMoreVariant.EventTrigger -> MoreOfInstall.EventTrigger(source = from.source())
        FlatInInstallMoreVariant.TemplateSettingsChanged -> MoreOfInstall.TemplateSettingsChanged
        FlatInInstallMoreVariant.TemplateChanged -> MoreOfInstall.TemplateChanged
        else -> throw BadBytes("MoreOfInstall $variant")
    }

    fun inInstallAccessOperation(from: FlatInInstallAccessOperation): AccessOperationOfInstall = AccessOperationOfInstall(
        service = from.service(),
        name = from.name(),
        text = from.text(inInstallAccessOperationText)?.let { inInstallProse(it) },
    )

    fun inInstallRecipient(from: FlatInInstallRecipient): RecipientOfInstall = when (val variant = from.variant()) {
        FlatInInstallRecipientVariant.Running -> RecipientOfInstall.Running
        FlatInInstallRecipientVariant.Audience -> RecipientOfInstall.Audience
        FlatInInstallRecipientVariant.Named -> RecipientOfInstall.Named(name = from.name())
        else -> throw BadBytes("RecipientOfInstall $variant")
    }

    fun inInstallPlugin(from: FlatInInstallPlugin): PluginOfInstall = PluginOfInstall(
        `package` = from.packageIt(),
        version = from.version(),
        service = from.service(inInstallPluginService)?.let { inInstallService(it) },
        scopes = list(from.scopesLength()) { inInstallScopeRow(from.scopes(inInstallPluginScopes, it)) },
        needs = list(from.needsLength()) { inInstallNeed(from.needs(inInstallPluginNeeds, it)) },
        warnings = list(from.warningsLength()) { inInstallProse(from.warnings(inInstallPluginWarnings, it)) },
        update = from.update(inInstallPluginUpdate)?.let { inInstallPluginUpdate(it) },
    )

    fun inInstallService(from: FlatInInstallService): ServiceOfInstall = ServiceOfInstall(
        name = from.name(),
        address = from.address(),
        tools = inInstallTools(from.tools(inInstallServiceTools)),
        scopes = list(from.scopesLength()) { inInstallScope(from.scopes(inInstallServiceScopes, it)) },
    )

    fun inInstallTools(from: FlatInInstallTools): ToolsOfInstall = when (val variant = from.variant()) {
        FlatInInstallToolsVariant.Reviewed -> ToolsOfInstall.Reviewed(reads = from.reads(), writes = from.writes())
        FlatInInstallToolsVariant.FromTheServer -> ToolsOfInstall.FromTheServer
        FlatInInstallToolsVariant.Other -> ToolsOfInstall.Other(word = from.word())
        else -> throw BadBytes("ToolsOfInstall $variant")
    }

    fun inInstallScope(from: FlatInInstallScope): ScopeOfInstall = ScopeOfInstall(
        scope = from.scope(),
        label = from.label(),
    )

    fun inInstallScopeRow(from: FlatInInstallScopeRow): ScopeRowOfInstall = ScopeRowOfInstall(
        scope = inInstallScope(from.scope(inInstallScopeRowScope)),
        mark = if (from.hasMark()) inInstallMark(from.mark()) else null,
    )

    fun inInstallMark(number: Int): MarkOfInstall = MarkOfInstall.entries[number]

    fun inInstallNeed(from: FlatInInstallNeed): NeedOfInstall = NeedOfInstall(
        provider = from.provider(),
        address = from.address(),
    )

    fun inInstallPluginUpdate(from: FlatInInstallPluginUpdate): PluginUpdateOfInstall = PluginUpdateOfInstall(
        from = from.from(),
        keepsAccess = from.keepsAccess(),
        rows = list(from.rowsLength()) { inInstallPluginRow(from.rows(inInstallPluginUpdateRows, it)) },
    )

    fun inInstallPluginRow(from: FlatInInstallPluginRow): PluginRowOfInstall = when (val variant = from.variant()) {
        FlatInInstallPluginRowVariant.ServiceAdded -> PluginRowOfInstall.ServiceAdded(
            service = inInstallService(from.service(inInstallPluginRowServiceAddedService)),
        )
        FlatInInstallPluginRowVariant.ServiceRemoved -> PluginRowOfInstall.ServiceRemoved(
            service = inInstallService(from.service(inInstallPluginRowServiceRemovedService)),
        )
        FlatInInstallPluginRowVariant.Address -> PluginRowOfInstall.Address(before = from.before(), after = from.after())
        FlatInInstallPluginRowVariant.Tools -> PluginRowOfInstall.Tools(before = from.before(), after = from.after())
        FlatInInstallPluginRowVariant.SignIn -> PluginRowOfInstall.SignIn(
            before = from.signInBefore(inInstallPluginRowSignInSignInBefore)?.let { inInstallNeed(it) },
            after = from.signInAfter(inInstallPluginRowSignInSignInAfter)?.let { inInstallNeed(it) },
        )
        FlatInInstallPluginRowVariant.Action -> PluginRowOfInstall.Action(
            name = from.name(),
            change = inInstallChanged(from.change(inInstallPluginRowActionChange)),
            before = from.actionBefore(inInstallPluginRowActionActionBefore)?.let { inInstallPluginAction(it) },
            after = from.actionAfter(inInstallPluginRowActionActionAfter)?.let { inInstallPluginAction(it) },
            also = list(from.alsoLength()) { from.also(it) },
        )
        else -> throw BadBytes("PluginRowOfInstall $variant")
    }

    fun inInstallPluginAction(from: FlatInInstallPluginAction): PluginActionOfInstall = PluginActionOfInstall(
        risk = inInstallRisk(from.risk(inInstallPluginActionRisk)),
        asksFirst = from.asksFirst(),
        targets = list(from.targetsLength()) { from.targets(it) },
        title = from.title(),
        sendsEmail = from.sendsEmail(),
        isUnavailable = from.isUnavailable(),
        returnsCredentials = from.returnsCredentials(),
        hasLimitedInputs = from.hasLimitedInputs(),
    )

    fun inInstallRisk(from: FlatInInstallRisk): RiskOfInstall = when (val variant = from.variant()) {
        FlatInInstallRiskVariant.Read -> RiskOfInstall.Read
        FlatInInstallRiskVariant.Write -> RiskOfInstall.Write
        FlatInInstallRiskVariant.Destructive -> RiskOfInstall.Destructive
        FlatInInstallRiskVariant.Other -> RiskOfInstall.Other(word = from.word())
        else -> throw BadBytes("RiskOfInstall $variant")
    }

    fun inInstallSignIn(from: FlatInInstallSignIn): SignInOfInstall = SignInOfInstall(
        need = inInstallNeed(from.need(inInstallSignInNeed)),
        reference = from.reference(),
        neededBy = list(from.neededByLength()) { inInstallNeededBy(from.neededBy(inInstallSignInNeededBy, it)) },
    )

    fun inInstallNeededBy(from: FlatInInstallNeededBy): NeededByOfInstall = NeededByOfInstall(
        `package` = from.packageIt(),
        version = from.version(),
        module = from.module(),
    )

    fun inInstallChoices(from: FlatInInstallChoices): ChoicesOfInstall = ChoicesOfInstall(
        key = from.key(),
        label = from.label(),
        note = from.note(inInstallChoicesNote)?.let { inInstallProse(it) },
        packages = list(from.packagesLength()) { pairOfTextAndText(from.packages(inInstallChoicesPackages, it)) },
        kind = inInstallChoiceKind(from.kind(inInstallChoicesKind)),
        least = from.least(),
        most = from.most(),
        options = list(from.optionsLength()) { inInstallChoice(from.options(inInstallChoicesOptions, it)) },
    )

    fun inInstallChoiceKind(from: FlatInInstallChoiceKind): ChoiceKindOfInstall = when (val variant = from.variant()) {
        FlatInInstallChoiceKindVariant.Ability -> ChoiceKindOfInstall.Ability(module = from.module())
        FlatInInstallChoiceKindVariant.Destination -> ChoiceKindOfInstall.Destination
        FlatInInstallChoiceKindVariant.Fonsos -> ChoiceKindOfInstall.Fonsos
        FlatInInstallChoiceKindVariant.Other -> ChoiceKindOfInstall.Other(word = from.word())
        else -> throw BadBytes("ChoiceKindOfInstall $variant")
    }

    fun inInstallChoice(from: FlatInInstallChoice): ChoiceOfInstall = ChoiceOfInstall(
        id = from.id(),
        label = from.label(),
        needsItsId = from.needsItsId(),
    )

    fun inInstallUpdate(from: FlatInInstallUpdate): UpdateOfInstall = UpdateOfInstall(
        files = list(from.filesLength()) { inInstallFiles(from.files(inInstallUpdateFiles, it)) },
        usedBy = from.usedBy(inInstallUpdateUsedBy)?.let { inInstallUsedBy(it) },
        addsNoAccess = from.addsNoAccess(),
    )

    fun inInstallFiles(from: FlatInInstallFiles): FilesOfInstall = FilesOfInstall(
        `package` = from.packageIt(),
        before = inInstallArchive(from.before(inInstallFilesBefore)),
        after = inInstallArchive(from.after(inInstallFilesAfter)),
        canBeCompared = from.canBeCompared(),
    )

    fun inInstallArchive(from: FlatInInstallArchive): ArchiveOfInstall = ArchiveOfInstall(
        version = from.version(),
        digest = from.digest(),
    )

    fun inInstallUsedBy(from: FlatInInstallUsedBy): UsedByOfInstall = UsedByOfInstall(
        users = list(from.usersLength()) { inInstallUser(from.users(inInstallUsedByUsers, it)) },
        total = from.total(),
        isCut = from.isCut(),
    )

    fun inInstallUser(from: FlatInInstallUser): UserOfInstall = UserOfInstall(
        fonso = from.fonso(),
        `package` = from.packageIt(),
        detach = from.detach(),
    )

    fun inInstallFlaw(from: FlatInInstallFlaw): FlawOfInstall = FlawOfInstall(
        place = from.place(),
        wrong = inInstallWrong(from.wrong(inInstallFlawWrong)),
    )

    fun inInstallWrong(from: FlatInInstallWrong): WrongOfInstall = when (val variant = from.variant()) {
        FlatInInstallWrongVariant.NotKnown -> WrongOfInstall.NotKnown(word = from.word())
        FlatInInstallWrongVariant.NotReadable -> WrongOfInstall.NotReadable
        FlatInInstallWrongVariant.Contradicts -> WrongOfInstall.Contradicts
        FlatInInstallWrongVariant.Hidden -> WrongOfInstall.Hidden
        else -> throw BadBytes("WrongOfInstall $variant")
    }

    fun inInstallChanges(from: FlatInInstallChanges, last: ChangesOfInstall? = null): ChangesOfInstall = ChangesOfInstall(
        before = if (from.beforeSame()) before(last).before else inInstallReview(from.before(inInstallChangesBefore)),
        packages = list(from.packagesLength()) { inInstallDifference(from.packages(inInstallChangesPackages, it)) },
    )

    fun inInstallDifference(from: FlatInInstallDifference): DifferenceOfInstall = DifferenceOfInstall(
        `package` = from.packageIt(),
        aspects = list(from.aspectsLength()) { inInstallAspect(from.aspects(it)) },
    )

    fun inInstallAspect(number: Int): AspectOfInstall = AspectOfInstall.entries[number]

    fun inInstallChoosing(from: FlatInInstallChoosing): ChoosingOfInstall = ChoosingOfInstall(
        list = from.list(),
        chosen = list(from.chosenLength()) { from.chosen(it) },
        onlyHere = list(from.onlyHereLength()) { from.onlyHere(it) },
    )

    fun inInstallAccessBox(from: FlatInInstallAccessBox): AccessBoxOfInstall = AccessBoxOfInstall(
        `package` = from.packageIt(),
        title = inInstallProse(from.title(inInstallAccessBoxTitle)),
        more = list(from.moreLength()) { inInstallMore(from.more(inInstallAccessBoxMore, it)) },
        ticked = from.ticked(),
    )

    fun inInstallPermissions(from: FlatInInstallPermissions): PermissionsOfInstall = PermissionsOfInstall(
        ticked = from.ticked(),
        most = from.most(),
        size = if (from.hasSize()) from.size() else null,
        room = from.room(),
    )

    fun inInstallEnd(from: FlatInInstallEnd): EndOfInstall = when (val variant = from.variant()) {
        FlatInInstallEndVariant.At -> EndOfInstall.At(at = from.at())
        FlatInInstallEndVariant.NotKnown -> EndOfInstall.NotKnown
        else -> throw BadBytes("EndOfInstall $variant")
    }

    fun inInstallNoYes(from: FlatInInstallNoYes): NoYesOfInstall = when (val variant = from.variant()) {
        FlatInInstallNoYesVariant.NoComputerName -> NoYesOfInstall.NoComputerName
        FlatInInstallNoYesVariant.NotWhatWasAsked -> NoYesOfInstall.NotWhatWasAsked
        FlatInInstallNoYesVariant.ForAProposal -> NoYesOfInstall.ForAProposal
        FlatInInstallNoYesVariant.UpdateTheApp -> NoYesOfInstall.UpdateTheApp(places = from.places())
        FlatInInstallNoYesVariant.NotClear -> NoYesOfInstall.NotClear(places = from.places())
        FlatInInstallNoYesVariant.Hidden -> NoYesOfInstall.Hidden(places = from.places())
        FlatInInstallNoYesVariant.Incomplete -> NoYesOfInstall.Incomplete(packages = from.packages())
        FlatInInstallNoYesVariant.FlowUpdate -> NoYesOfInstall.FlowUpdate(
            `package` = from.packageIt(),
            why = inInstallFlowUpdateWhy(from.why()),
        )
        FlatInInstallNoYesVariant.AllowMoreAccess -> NoYesOfInstall.AllowMoreAccess
        FlatInInstallNoYesVariant.Expired -> NoYesOfInstall.Expired
        FlatInInstallNoYesVariant.ReadingTicks -> NoYesOfInstall.ReadingTicks
        FlatInInstallNoYesVariant.TicksNotRead -> NoYesOfInstall.TicksNotRead
        FlatInInstallNoYesVariant.CannotSign -> NoYesOfInstall.CannotSign(
            pale = all.approval.inApprovalPale(from.pale(inInstallNoYesCannotSignPale)),
        )
        FlatInInstallNoYesVariant.TooLarge -> NoYesOfInstall.TooLarge
        FlatInInstallNoYesVariant.Choose -> NoYesOfInstall.Choose(
            list = from.list(),
            least = from.least(),
            most = from.most(),
            chosen = from.chosen(),
        )
        else -> throw BadBytes("NoYesOfInstall $variant")
    }

    fun inInstallFlowUpdateWhy(number: Int): FlowUpdateWhyOfInstall = FlowUpdateWhyOfInstall.entries[number]

    fun inInstallTextPage(from: FlatInInstallTextPage): TextPageOfInstall = TextPageOfInstall(
        id = TextIdOfInstall(from.id()),
        of = inInstallTextOf(from.of(inInstallTextPageOf)),
        state = inInstallTextState(from.state(inInstallTextPageState)),
    )

    fun inInstallTextOf(from: FlatInInstallTextOf): TextOfOfInstall = when (val variant = from.variant()) {
        FlatInInstallTextOfVariant.Source -> TextOfOfInstall.Source(`package` = from.packageIt())
        FlatInInstallTextOfVariant.Files -> TextOfOfInstall.Files(`package` = from.packageIt())
        else -> throw BadBytes("TextOfOfInstall $variant")
    }

    fun inInstallTextState(from: FlatInInstallTextState): TextStateOfInstall = when (val variant = from.variant()) {
        FlatInInstallTextStateVariant.Loading -> TextStateOfInstall.Loading(here = from.here(), of = from.of())
        FlatInInstallTextStateVariant.Ready -> TextStateOfInstall.Ready
        FlatInInstallTextStateVariant.Failed -> TextStateOfInstall.Failed
        else -> throw BadBytes("TextStateOfInstall $variant")
    }

    fun inInstallLine(from: FlatInInstallLine): LineOfInstall = when (val variant = from.variant()) {
        FlatInInstallLineVariant.ReviewChanged -> LineOfInstall.ReviewChanged
        FlatInInstallLineVariant.NotSent -> LineOfInstall.NotSent(notSent = inInstallNotSent(from.notSent()))
        FlatInInstallLineVariant.NoAnswer -> LineOfInstall.NoAnswer
        FlatInInstallLineVariant.PermissionsChanged -> LineOfInstall.PermissionsChanged
        FlatInInstallLineVariant.NothingApproved -> LineOfInstall.NothingApproved
        FlatInInstallLineVariant.NoCheck -> LineOfInstall.NoCheck(why = all.approval.inApprovalNoCheck(from.why()))
        FlatInInstallLineVariant.Signed -> LineOfInstall.Signed(
            line = all.approval.inApprovalSignedLine(from.line(inInstallLineSignedLine)),
        )
        else -> throw BadBytes("LineOfInstall $variant")
    }

    fun inInstallText(from: FlatInInstallText): TextOfInstall = TextOfInstall(
        id = TextIdOfInstall(from.id()),
        of = inInstallTextOf(from.of(inInstallTextOf)),
        content = inInstallTextContent(from.content(inInstallTextContent)),
    )

    fun inInstallTextContent(from: FlatInInstallTextContent): TextContentOfInstall = when (val variant = from.variant()) {
        FlatInInstallTextContentVariant.Source -> TextContentOfInstall.Source(
            language = from.language(),
            text = inInstallProse(from.text(inInstallTextContentSourceText)),
        )
        FlatInInstallTextContentVariant.Files -> TextContentOfInstall.Files(
            comparison = inInstallComparison(from.comparison(inInstallTextContentFilesComparison)),
        )
        else -> throw BadBytes("TextContentOfInstall $variant")
    }

    fun inInstallComparison(from: FlatInInstallComparison): ComparisonOfInstall = ComparisonOfInstall(
        files = list(from.filesLength()) { inInstallFileChange(from.files(inInstallComparisonFiles, it)) },
        filesAreCut = from.filesAreCut(),
        usedBy = from.usedBy(inInstallComparisonUsedBy)?.let { inInstallUsedBy(it) },
    )

    fun inInstallFileChange(from: FlatInInstallFileChange): FileChangeOfInstall = FileChangeOfInstall(
        path = from.path(),
        change = inInstallChanged(from.change(inInstallFileChangeChange)),
        before = from.before(inInstallFileChangeBefore)?.let { inInstallFileState(it) },
        after = from.after(inInstallFileChangeAfter)?.let { inInstallFileState(it) },
        lines = from.lines(inInstallFileChangeLines)?.let { inInstallProse(it) },
    )

    fun inInstallFileState(from: FlatInInstallFileState): FileStateOfInstall = FileStateOfInstall(
        bytes = from.bytes(),
        digest = from.digest(),
    )

    private fun pairOfInInstallComputerAndInInstallHere(from: FlatPairOfInInstallComputerAndInInstallHere) = Pair(inInstallComputer(from.first(pairOfInInstallComputerAndInInstallHereFirst)), inInstallHere(from.second(pairOfInInstallComputerAndInInstallHereSecond)))

    private fun pairOfTextAndText(from: FlatPairOfTextAndText) = Pair(from.first(), from.second())
}
