// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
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
import io.cortexkit.alfonso.bridge.install.Changed as ChangedOfInstall
import io.cortexkit.alfonso.bridge.install.Changelog as ChangelogOfInstall
import io.cortexkit.alfonso.bridge.install.ChangelogEntry as ChangelogEntryOfInstall
import io.cortexkit.alfonso.bridge.install.Changes as ChangesOfInstall
import io.cortexkit.alfonso.bridge.install.Choice as ChoiceOfInstall
import io.cortexkit.alfonso.bridge.install.ChoiceKind as ChoiceKindOfInstall
import io.cortexkit.alfonso.bridge.install.Choices as ChoicesOfInstall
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
import io.cortexkit.alfonso.bridge.install.From as FromOfInstall
import io.cortexkit.alfonso.bridge.install.Here as HereOfInstall
import io.cortexkit.alfonso.bridge.install.Line as LineOfInstall
import io.cortexkit.alfonso.bridge.install.More as MoreOfInstall
import io.cortexkit.alfonso.bridge.install.Need as NeedOfInstall
import io.cortexkit.alfonso.bridge.install.NeededBy as NeededByOfInstall
import io.cortexkit.alfonso.bridge.install.NoYes as NoYesOfInstall
import io.cortexkit.alfonso.bridge.install.NotChecked as NotCheckedOfInstall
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
import io.cortexkit.alfonso.bridge.install.TextOf as TextOfOfInstall
import io.cortexkit.alfonso.bridge.install.TextPage as TextPageOfInstall
import io.cortexkit.alfonso.bridge.install.TextState as TextStateOfInstall
import io.cortexkit.alfonso.bridge.install.Tools as ToolsOfInstall
import io.cortexkit.alfonso.bridge.install.UnderWay as UnderWayOfInstall
import io.cortexkit.alfonso.bridge.install.Update as UpdateOfInstall
import io.cortexkit.alfonso.bridge.install.UsedBy as UsedByOfInstall
import io.cortexkit.alfonso.bridge.install.User as UserOfInstall
import io.cortexkit.alfonso.bridge.install.What as WhatOfInstall
import io.cortexkit.alfonso.bridge.install.Wrong as WrongOfInstall

/** Each function puts one value into the buffer and returns its place there. */
internal class InstallDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inInstallProse(from: ProseOfInstall): Int {
        val paragraphs = places(from.paragraphs) { all.approval.inApprovalParagraph(it) }
        FlatInInstallProse.startInInstallProse(to)
        FlatInInstallProse.addParagraphs(to, paragraphs)
        return FlatInInstallProse.endInInstallProse(to)
    }

    fun inInstallAsked(from: AskedOfInstall): Int {
        val computer = text(from.computer)
        val what = inInstallWhat(from.what)
        val kind = inInstallPackageKind(from.kind)
        val name = text(from.name)
        val version = text(from.version)
        val content = from.content?.let { text(it) } ?: 0
        val title = from.title?.let { text(it) } ?: 0
        FlatInInstallAsked.startInInstallAsked(to)
        FlatInInstallAsked.addComputer(to, computer)
        FlatInInstallAsked.addWhat(to, what)
        FlatInInstallAsked.addKind(to, kind)
        FlatInInstallAsked.addName(to, name)
        FlatInInstallAsked.addVersion(to, version)
        FlatInInstallAsked.addContent(to, content)
        FlatInInstallAsked.addTitle(to, title)
        return FlatInInstallAsked.endInInstallAsked(to)
    }

    fun inInstallWhat(from: WhatOfInstall): Int = when (from) {
        WhatOfInstall.Add -> {
            FlatInInstallWhat.startInInstallWhat(to)
            FlatInInstallWhat.addVariant(to, FlatInInstallWhatVariant.Add)
            FlatInInstallWhat.endInInstallWhat(to)
        }
        is WhatOfInstall.Update -> {
            val itsFrom = from.from?.let { text(it) } ?: 0
            FlatInInstallWhat.startInInstallWhat(to)
            FlatInInstallWhat.addVariant(to, FlatInInstallWhatVariant.Update)
            FlatInInstallWhat.addFrom(to, itsFrom)
            FlatInInstallWhat.endInInstallWhat(to)
        }
        WhatOfInstall.ApproveHere -> {
            FlatInInstallWhat.startInInstallWhat(to)
            FlatInInstallWhat.addVariant(to, FlatInInstallWhatVariant.ApproveHere)
            FlatInInstallWhat.endInInstallWhat(to)
        }
    }

    fun inInstallPackageKind(from: PackageKindOfInstall): Int = when (from) {
        PackageKindOfInstall.Skill -> {
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.Skill)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
        PackageKindOfInstall.Persona -> {
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.Persona)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
        PackageKindOfInstall.Ability -> {
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.Ability)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
        PackageKindOfInstall.Flow -> {
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.Flow)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
        PackageKindOfInstall.Plugin -> {
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.Plugin)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
        PackageKindOfInstall.MemoryPack -> {
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.MemoryPack)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
        is PackageKindOfInstall.Other -> {
            val word = text(from.word)
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.Other)
            FlatInInstallPackageKind.addWord(to, word)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
    }

    fun inInstallUnderWay(from: UnderWayOfInstall): Int {
        val asked = inInstallAsked(from.asked)
        val state = inInstallState(from.state)
        FlatInInstallUnderWay.startInInstallUnderWay(to)
        FlatInInstallUnderWay.addAsked(to, asked)
        FlatInInstallUnderWay.addState(to, state)
        FlatInInstallUnderWay.addIsInstalling(to, from.isInstalling)
        return FlatInInstallUnderWay.endInInstallUnderWay(to)
    }

    fun inInstallState(from: StateOfInstall): Int = when (from) {
        StateOfInstall.Checking -> {
            FlatInInstallState.startInInstallState(to)
            FlatInInstallState.addVariant(to, FlatInInstallStateVariant.Checking)
            FlatInInstallState.endInInstallState(to)
        }
        StateOfInstall.Reviewing -> {
            FlatInInstallState.startInInstallState(to)
            FlatInInstallState.addVariant(to, FlatInInstallStateVariant.Reviewing)
            FlatInInstallState.endInInstallState(to)
        }
        StateOfInstall.Signing -> {
            FlatInInstallState.startInInstallState(to)
            FlatInInstallState.addVariant(to, FlatInInstallStateVariant.Signing)
            FlatInInstallState.endInInstallState(to)
        }
        is StateOfInstall.Failed -> {
            val failure = inInstallFailure(from.failure)
            FlatInInstallState.startInInstallState(to)
            FlatInInstallState.addVariant(to, FlatInInstallStateVariant.Failed)
            FlatInInstallState.addFailure(to, failure)
            FlatInInstallState.endInInstallState(to)
        }
        StateOfInstall.Saving -> {
            FlatInInstallState.startInInstallState(to)
            FlatInInstallState.addVariant(to, FlatInInstallStateVariant.Saving)
            FlatInInstallState.endInInstallState(to)
        }
        is StateOfInstall.NoReply -> {
            FlatInInstallState.startInInstallState(to)
            FlatInInstallState.addVariant(to, FlatInInstallStateVariant.NoReply)
            FlatInInstallState.addIsAsking(to, from.isAsking)
            FlatInInstallState.endInInstallState(to)
        }
        StateOfInstall.NeverArrived -> {
            FlatInInstallState.startInInstallState(to)
            FlatInInstallState.addVariant(to, FlatInInstallStateVariant.NeverArrived)
            FlatInInstallState.endInInstallState(to)
        }
        is StateOfInstall.Saved -> {
            val saved = inInstallSaved(from.saved)
            FlatInInstallState.startInInstallState(to)
            FlatInInstallState.addVariant(to, FlatInInstallStateVariant.Saved)
            FlatInInstallState.addSaved(to, saved)
            FlatInInstallState.endInInstallState(to)
        }
        is StateOfInstall.Refused -> {
            val refusal = inInstallRefusal(from.refusal)
            FlatInInstallState.startInInstallState(to)
            FlatInInstallState.addVariant(to, FlatInInstallStateVariant.Refused)
            FlatInInstallState.addRefusal(to, refusal)
            FlatInInstallState.endInInstallState(to)
        }
        is StateOfInstall.NotSent -> {
            FlatInInstallState.startInInstallState(to)
            FlatInInstallState.addVariant(to, FlatInInstallStateVariant.NotSent)
            FlatInInstallState.addNotSent(to, from.notSent.ordinal)
            FlatInInstallState.endInInstallState(to)
        }
    }

    fun inInstallFailure(from: FailureOfInstall): Int = when (from) {
        FailureOfInstall.NoAnswer -> {
            FlatInInstallFailure.startInInstallFailure(to)
            FlatInInstallFailure.addVariant(to, FlatInInstallFailureVariant.NoAnswer)
            FlatInInstallFailure.endInInstallFailure(to)
        }
        FailureOfInstall.NotReadable -> {
            FlatInInstallFailure.startInInstallFailure(to)
            FlatInInstallFailure.addVariant(to, FlatInInstallFailureVariant.NotReadable)
            FlatInInstallFailure.endInInstallFailure(to)
        }
        FailureOfInstall.OldReview -> {
            FlatInInstallFailure.startInInstallFailure(to)
            FlatInInstallFailure.addVariant(to, FlatInInstallFailureVariant.OldReview)
            FlatInInstallFailure.endInInstallFailure(to)
        }
        is FailureOfInstall.FileMismatch -> {
            val packageIt = text(from.`package`)
            FlatInInstallFailure.startInInstallFailure(to)
            FlatInInstallFailure.addVariant(to, FlatInInstallFailureVariant.FileMismatch)
            FlatInInstallFailure.addPackageIt(to, packageIt)
            FlatInInstallFailure.endInInstallFailure(to)
        }
        is FailureOfInstall.Refused -> {
            val refusal = inInstallRefusal(from.refusal)
            FlatInInstallFailure.startInInstallFailure(to)
            FlatInInstallFailure.addVariant(to, FlatInInstallFailureVariant.Refused)
            FlatInInstallFailure.addRefusal(to, refusal)
            FlatInInstallFailure.endInInstallFailure(to)
        }
    }

    fun inInstallRefusal(from: RefusalOfInstall): Int = when (from) {
        RefusalOfInstall.Changed -> {
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.Changed)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        RefusalOfInstall.Replaced -> {
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.Replaced)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        RefusalOfInstall.Expired -> {
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.Expired)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        RefusalOfInstall.NotThere -> {
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.NotThere)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        is RefusalOfInstall.Incomplete -> {
            val packages = places(from.packages) { inInstallNotChecked(it) }
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.Incomplete)
            FlatInInstallRefusal.addPackages(to, packages)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        RefusalOfInstall.ForAProposal -> {
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.ForAProposal)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        RefusalOfInstall.Declined -> {
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.Declined)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        is RefusalOfInstall.NobodyToAsk -> {
            val reason = from.reason?.let { text(it) } ?: 0
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.NobodyToAsk)
            FlatInInstallRefusal.addReason(to, reason)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        RefusalOfInstall.NotNeeded -> {
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.NotNeeded)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        is RefusalOfInstall.WrongChoice -> {
            val list = from.list?.let { text(it) } ?: 0
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.WrongChoice)
            FlatInInstallRefusal.addList(to, list)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        RefusalOfInstall.OtherPermissions -> {
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.OtherPermissions)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        RefusalOfInstall.Applying -> {
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.Applying)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        RefusalOfInstall.KeyWasUsed -> {
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.KeyWasUsed)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        is RefusalOfInstall.TooLarge -> {
            val tooLargePackages = places(from.packages) { pairOfTextAndText(it) }
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.TooLarge)
            FlatInInstallRefusal.addTooLargePackages(to, tooLargePackages)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        is RefusalOfInstall.ModuleSilent -> {
            val module = from.module?.let { text(it) } ?: 0
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.ModuleSilent)
            FlatInInstallRefusal.addModule(to, module)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        is RefusalOfInstall.ModuleRefused -> {
            val module = from.module?.let { text(it) } ?: 0
            val moduleRefusedPackages = places(from.packages) { text(it) }
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.ModuleRefused)
            FlatInInstallRefusal.addModule(to, module)
            FlatInInstallRefusal.addModuleRefusedPackages(to, moduleRefusedPackages)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        is RefusalOfInstall.ModuleBroken -> {
            val module = from.module?.let { text(it) } ?: 0
            val packageIt = from.`package`?.let { text(it) } ?: 0
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.ModuleBroken)
            FlatInInstallRefusal.addModule(to, module)
            FlatInInstallRefusal.addPackageIt(to, packageIt)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        is RefusalOfInstall.HeldByAnother -> {
            val packageIt = from.`package`?.let { text(it) } ?: 0
            val by = places(from.by) { text(it) }
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.HeldByAnother)
            FlatInInstallRefusal.addPackageIt(to, packageIt)
            FlatInInstallRefusal.addBy(to, by)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        is RefusalOfInstall.NeedsNewerApp -> {
            val feature = from.feature?.let { text(it) } ?: 0
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.NeedsNewerApp)
            FlatInInstallRefusal.addFeature(to, feature)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        RefusalOfInstall.NotAllowed -> {
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.NotAllowed)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
        is RefusalOfInstall.Other -> {
            val word = text(from.word)
            FlatInInstallRefusal.startInInstallRefusal(to)
            FlatInInstallRefusal.addVariant(to, FlatInInstallRefusalVariant.Other)
            FlatInInstallRefusal.addWord(to, word)
            FlatInInstallRefusal.endInInstallRefusal(to)
        }
    }

    fun inInstallNotChecked(from: NotCheckedOfInstall): Int {
        val packageIt = text(from.`package`)
        val version = text(from.version)
        val module = from.module?.let { text(it) } ?: 0
        val code = text(from.code)
        FlatInInstallNotChecked.startInInstallNotChecked(to)
        FlatInInstallNotChecked.addPackageIt(to, packageIt)
        FlatInInstallNotChecked.addVersion(to, version)
        FlatInInstallNotChecked.addModule(to, module)
        FlatInInstallNotChecked.addCode(to, code)
        return FlatInInstallNotChecked.endInInstallNotChecked(to)
    }

    fun inInstallSaved(from: SavedOfInstall): Int {
        val version = text(from.version)
        val computers = places(from.computers) { pairOfInInstallComputerAndInInstallHere(it) }
        FlatInInstallSaved.startInInstallSaved(to)
        FlatInInstallSaved.addVersion(to, version)
        FlatInInstallSaved.addComputers(to, computers)
        return FlatInInstallSaved.endInInstallSaved(to)
    }

    fun inInstallComputer(from: ComputerOfInstall): Int {
        val id = text(from.id)
        val name = text(from.name)
        FlatInInstallComputer.startInInstallComputer(to)
        FlatInInstallComputer.addId(to, id)
        FlatInInstallComputer.addName(to, name)
        FlatInInstallComputer.addSharesItsName(to, from.sharesItsName)
        return FlatInInstallComputer.endInInstallComputer(to)
    }

    fun inInstallHere(from: HereOfInstall): Int = when (from) {
        HereOfInstall.Ready -> {
            FlatInInstallHere.startInInstallHere(to)
            FlatInInstallHere.addVariant(to, FlatInInstallHereVariant.Ready)
            FlatInInstallHere.endInInstallHere(to)
        }
        is HereOfInstall.Waiting -> {
            val modules = places(from.modules) { text(it) }
            FlatInInstallHere.startInInstallHere(to)
            FlatInInstallHere.addVariant(to, FlatInInstallHereVariant.Waiting)
            FlatInInstallHere.addModules(to, modules)
            FlatInInstallHere.endInInstallHere(to)
        }
        HereOfInstall.NeedsApproval -> {
            FlatInInstallHere.startInInstallHere(to)
            FlatInInstallHere.addVariant(to, FlatInInstallHereVariant.NeedsApproval)
            FlatInInstallHere.endInInstallHere(to)
        }
        HereOfInstall.NotAvailable -> {
            FlatInInstallHere.startInInstallHere(to)
            FlatInInstallHere.addVariant(to, FlatInInstallHereVariant.NotAvailable)
            FlatInInstallHere.endInInstallHere(to)
        }
        HereOfInstall.NotKnown -> {
            FlatInInstallHere.startInInstallHere(to)
            FlatInInstallHere.addVariant(to, FlatInInstallHereVariant.NotKnown)
            FlatInInstallHere.endInInstallHere(to)
        }
        HereOfInstall.Offline -> {
            FlatInInstallHere.startInInstallHere(to)
            FlatInInstallHere.addVariant(to, FlatInInstallHereVariant.Offline)
            FlatInInstallHere.endInInstallHere(to)
        }
    }

    fun inInstallPage(from: PageOfInstall): Int {
        val asked = inInstallAsked(from.asked)
        val computer = inInstallComputer(from.computer)
        val state = inInstallState(from.state)
        val review = from.review?.let { inInstallReview(it) } ?: 0
        val changed = from.changed?.let { inInstallChanges(it) } ?: 0
        val choosing = places(from.choosing) { inInstallChoosing(it) }
        val access = places(from.access) { inInstallAccessBox(it) }
        val ticksAllow = from.ticksAllow?.let { all.approval.inApprovalTicksAllow(it) } ?: 0
        val permissions = from.permissions?.let { inInstallPermissions(it) } ?: 0
        val rows = from.rows?.let { all.approval.inApprovalRows(it) } ?: 0
        val end = from.end?.let { inInstallEnd(it) } ?: 0
        val noYes = from.noYes?.let { inInstallNoYes(it) } ?: 0
        val text = from.text?.let { inInstallTextPage(it) } ?: 0
        val line = from.line?.let { inInstallLine(it) } ?: 0
        FlatInInstallPage.startInInstallPage(to)
        FlatInInstallPage.addAsked(to, asked)
        FlatInInstallPage.addComputer(to, computer)
        FlatInInstallPage.addVersion(to, from.version.number)
        FlatInInstallPage.addChoices(to, from.choices.number)
        FlatInInstallPage.addState(to, state)
        FlatInInstallPage.addReview(to, review)
        FlatInInstallPage.addChanged(to, changed)
        FlatInInstallPage.addChoosing(to, choosing)
        FlatInInstallPage.addChoicesAreFixed(to, from.choicesAreFixed)
        FlatInInstallPage.addAccess(to, access)
        FlatInInstallPage.addTicksAllow(to, ticksAllow)
        FlatInInstallPage.addPermissions(to, permissions)
        FlatInInstallPage.addRows(to, rows)
        FlatInInstallPage.addAsksTwice(to, from.asksTwice)
        FlatInInstallPage.addEnd(to, end)
        FlatInInstallPage.addNoYes(to, noYes)
        FlatInInstallPage.addCanSayYes(to, from.canSayYes)
        FlatInInstallPage.addWaitsForTheEnd(to, from.waitsForTheEnd)
        FlatInInstallPage.addYesReadyAt(to, from.yesReadyAt)
        FlatInInstallPage.addReadyAt(to, from.readyAt)
        FlatInInstallPage.addText(to, text)
        FlatInInstallPage.addCanCheckAgain(to, from.canCheckAgain)
        FlatInInstallPage.addLine(to, line)
        return FlatInInstallPage.endInInstallPage(to)
    }

    fun inInstallReview(from: ReviewOfInstall): Int {
        val id = text(from.id)
        val digest = text(from.digest)
        val subject = inInstallSubject(from.subject)
        val proposal = from.proposal?.let { inInstallProposal(it) } ?: 0
        val notChecked = places(from.notChecked) { inInstallNotChecked(it) }
        val packages = places(from.packages) { inInstallPackage(it) }
        val sections = places(from.sections) { inInstallSection(it) }
        val signIns = places(from.signIns) { inInstallSignIn(it) }
        val choices = places(from.choices) { inInstallChoices(it) }
        val update = from.update?.let { inInstallUpdate(it) } ?: 0
        val flaws = places(from.flaws) { inInstallFlaw(it) }
        FlatInInstallReview.startInInstallReview(to)
        FlatInInstallReview.addId(to, id)
        FlatInInstallReview.addDigest(to, digest)
        FlatInInstallReview.addSubject(to, subject)
        FlatInInstallReview.addProposal(to, proposal)
        FlatInInstallReview.addIsComplete(to, from.isComplete)
        FlatInInstallReview.addNotChecked(to, notChecked)
        FlatInInstallReview.addPackages(to, packages)
        FlatInInstallReview.addSections(to, sections)
        FlatInInstallReview.addSignIns(to, signIns)
        FlatInInstallReview.addChoices(to, choices)
        FlatInInstallReview.addUpdate(to, update)
        FlatInInstallReview.addFlaws(to, flaws)
        return FlatInInstallReview.endInInstallReview(to)
    }

    fun inInstallSubject(from: SubjectOfInstall): Int {
        val kind = inInstallPackageKind(from.kind)
        val name = text(from.name)
        val version = text(from.version)
        val title = from.title?.let { text(it) } ?: 0
        val summary = inInstallProse(from.summary)
        FlatInInstallSubject.startInInstallSubject(to)
        FlatInInstallSubject.addKind(to, kind)
        FlatInInstallSubject.addName(to, name)
        FlatInInstallSubject.addVersion(to, version)
        FlatInInstallSubject.addTitle(to, title)
        FlatInInstallSubject.addSummary(to, summary)
        return FlatInInstallSubject.endInInstallSubject(to)
    }

    fun inInstallProposal(from: ProposalOfInstall): Int {
        val askedBy = from.askedBy?.let { text(it) } ?: 0
        val hires = from.hires?.let { text(it) } ?: 0
        FlatInInstallProposal.startInInstallProposal(to)
        FlatInInstallProposal.addAskedBy(to, askedBy)
        FlatInInstallProposal.addHires(to, hires)
        return FlatInInstallProposal.endInInstallProposal(to)
    }

    fun inInstallPackage(from: PackageOfInstall): Int {
        val name = text(from.name)
        val version = text(from.version)
        val kind = inInstallPackageKind(from.kind)
        val status = inInstallStatus(from.status)
        val itsFrom = inInstallFrom(from.from)
        val parents = places(from.parents) { text(it) }
        val summary = inInstallProse(from.summary)
        val skills = places(from.skills) { text(it) }
        val changelog = from.changelog?.let { inInstallChangelog(it) } ?: 0
        FlatInInstallPackage.startInInstallPackage(to)
        FlatInInstallPackage.addName(to, name)
        FlatInInstallPackage.addVersion(to, version)
        FlatInInstallPackage.addKind(to, kind)
        FlatInInstallPackage.addStatus(to, status)
        FlatInInstallPackage.addFrom(to, itsFrom)
        FlatInInstallPackage.addParents(to, parents)
        FlatInInstallPackage.addSummary(to, summary)
        FlatInInstallPackage.addSkills(to, skills)
        FlatInInstallPackage.addNeedsApprovalHere(to, from.needsApprovalHere)
        FlatInInstallPackage.addChangelog(to, changelog)
        return FlatInInstallPackage.endInInstallPackage(to)
    }

    fun inInstallStatus(from: StatusOfInstall): Int = when (from) {
        StatusOfInstall.Added -> {
            FlatInInstallStatus.startInInstallStatus(to)
            FlatInInstallStatus.addVariant(to, FlatInInstallStatusVariant.Added)
            FlatInInstallStatus.endInInstallStatus(to)
        }
        StatusOfInstall.Present -> {
            FlatInInstallStatus.startInInstallStatus(to)
            FlatInInstallStatus.addVariant(to, FlatInInstallStatusVariant.Present)
            FlatInInstallStatus.endInInstallStatus(to)
        }
        is StatusOfInstall.Updated -> {
            val itsFrom = text(from.from)
            FlatInInstallStatus.startInInstallStatus(to)
            FlatInInstallStatus.addVariant(to, FlatInInstallStatusVariant.Updated)
            FlatInInstallStatus.addFrom(to, itsFrom)
            FlatInInstallStatus.endInInstallStatus(to)
        }
        StatusOfInstall.Removed -> {
            FlatInInstallStatus.startInInstallStatus(to)
            FlatInInstallStatus.addVariant(to, FlatInInstallStatusVariant.Removed)
            FlatInInstallStatus.endInInstallStatus(to)
        }
        is StatusOfInstall.Other -> {
            val word = text(from.word)
            FlatInInstallStatus.startInInstallStatus(to)
            FlatInInstallStatus.addVariant(to, FlatInInstallStatusVariant.Other)
            FlatInInstallStatus.addWord(to, word)
            FlatInInstallStatus.endInInstallStatus(to)
        }
    }

    fun inInstallFrom(from: FromOfInstall): Int = when (from) {
        is FromOfInstall.Publisher -> {
            val scope = text(from.scope)
            val fingerprint = text(from.fingerprint)
            FlatInInstallFrom.startInInstallFrom(to)
            FlatInInstallFrom.addVariant(to, FlatInInstallFromVariant.Publisher)
            FlatInInstallFrom.addScope(to, scope)
            FlatInInstallFrom.addFingerprint(to, fingerprint)
            FlatInInstallFrom.addIsCertified(to, from.isCertified)
            FlatInInstallFrom.endInInstallFrom(to)
        }
        is FromOfInstall.GitHub -> {
            val content = text(from.content)
            FlatInInstallFrom.startInInstallFrom(to)
            FlatInInstallFrom.addVariant(to, FlatInInstallFromVariant.GitHub)
            FlatInInstallFrom.addContent(to, content)
            FlatInInstallFrom.endInInstallFrom(to)
        }
    }

    fun inInstallChangelog(from: ChangelogOfInstall): Int {
        val entries = places(from.entries) { inInstallChangelogEntry(it) }
        FlatInInstallChangelog.startInInstallChangelog(to)
        FlatInInstallChangelog.addEntries(to, entries)
        FlatInInstallChangelog.addEarlierAreMissing(to, from.earlierAreMissing)
        return FlatInInstallChangelog.endInInstallChangelog(to)
    }

    fun inInstallChangelogEntry(from: ChangelogEntryOfInstall): Int {
        val version = text(from.version)
        val changes = places(from.changes) { inInstallProse(it) }
        FlatInInstallChangelogEntry.startInInstallChangelogEntry(to)
        FlatInInstallChangelogEntry.addVersion(to, version)
        FlatInInstallChangelogEntry.addChanges(to, changes)
        return FlatInInstallChangelogEntry.endInInstallChangelogEntry(to)
    }

    fun inInstallSection(from: SectionOfInstall): Int {
        val module = text(from.module)
        val label = text(from.label)
        val content = inInstallContent(from.content)
        FlatInInstallSection.startInInstallSection(to)
        FlatInInstallSection.addModule(to, module)
        FlatInInstallSection.addLabel(to, label)
        FlatInInstallSection.addContent(to, content)
        return FlatInInstallSection.endInInstallSection(to)
    }

    fun inInstallContent(from: ContentOfInstall): Int = when (from) {
        is ContentOfInstall.Text -> {
            val text = inInstallProse(from.text)
            val packages = places(from.packages) { pairOfTextAndText(it) }
            FlatInInstallContent.startInInstallContent(to)
            FlatInInstallContent.addVariant(to, FlatInInstallContentVariant.Text)
            FlatInInstallContent.addText(to, text)
            FlatInInstallContent.addPackages(to, packages)
            FlatInInstallContent.endInInstallContent(to)
        }
        is ContentOfInstall.Flows -> {
            val flows = places(from.flows) { inInstallFlow(it) }
            FlatInInstallContent.startInInstallContent(to)
            FlatInInstallContent.addVariant(to, FlatInInstallContentVariant.Flows)
            FlatInInstallContent.addFlows(to, flows)
            FlatInInstallContent.endInInstallContent(to)
        }
        is ContentOfInstall.Plugins -> {
            val plugins = places(from.plugins) { inInstallPlugin(it) }
            FlatInInstallContent.startInInstallContent(to)
            FlatInInstallContent.addVariant(to, FlatInInstallContentVariant.Plugins)
            FlatInInstallContent.addPlugins(to, plugins)
            FlatInInstallContent.endInInstallContent(to)
        }
    }

    fun inInstallFlow(from: FlowOfInstall): Int {
        val packageIt = text(from.`package`)
        val version = text(from.version)
        val title = inInstallProse(from.title)
        val purpose = inInstallProse(from.purpose)
        val runs = inInstallProse(from.runs)
        val explanation = inInstallProse(from.explanation)
        val canRead = places(from.canRead) { text(it) }
        val canChange = places(from.canChange) { text(it) }
        val warnings = places(from.warnings) { inInstallProse(it) }
        val more = places(from.more) { pairOfTextAndText(it) }
        val source = inInstallSource(from.source)
        val update = from.update?.let { inInstallFlowUpdate(it) } ?: 0
        FlatInInstallFlow.startInInstallFlow(to)
        FlatInInstallFlow.addPackageIt(to, packageIt)
        FlatInInstallFlow.addVersion(to, version)
        FlatInInstallFlow.addIsPresent(to, from.isPresent)
        FlatInInstallFlow.addTitle(to, title)
        FlatInInstallFlow.addPurpose(to, purpose)
        FlatInInstallFlow.addRuns(to, runs)
        FlatInInstallFlow.addExplanation(to, explanation)
        FlatInInstallFlow.addCanRead(to, canRead)
        FlatInInstallFlow.addCanChange(to, canChange)
        FlatInInstallFlow.addWarnings(to, warnings)
        FlatInInstallFlow.addMore(to, more)
        FlatInInstallFlow.addSource(to, source)
        FlatInInstallFlow.addUpdate(to, update)
        return FlatInInstallFlow.endInInstallFlow(to)
    }

    fun inInstallSource(from: SourceOfInstall): Int {
        val language = text(from.language)
        val digest = text(from.digest)
        FlatInInstallSource.startInInstallSource(to)
        FlatInInstallSource.addLanguage(to, language)
        FlatInInstallSource.addBytes(to, from.bytes)
        FlatInInstallSource.addDigest(to, digest)
        return FlatInInstallSource.endInInstallSource(to)
    }

    fun inInstallFlowUpdate(from: FlowUpdateOfInstall): Int {
        val changes = from.changes?.let { inInstallProse(it) } ?: 0
        val rows = places(from.rows) { inInstallRow(it) }
        val access = from.access?.let { inInstallAccessChange(it) } ?: 0
        FlatInInstallFlowUpdate.startInInstallFlowUpdate(to)
        FlatInInstallFlowUpdate.addFrom(to, from.from)
        FlatInInstallFlowUpdate.addChanges(to, changes)
        FlatInInstallFlowUpdate.addRows(to, rows)
        FlatInInstallFlowUpdate.addAccess(to, access)
        return FlatInInstallFlowUpdate.endInInstallFlowUpdate(to)
    }

    fun inInstallRow(from: RowOfInstall): Int {
        val label = text(from.label)
        val change = inInstallChanged(from.change)
        val before = from.before?.let { text(it) } ?: 0
        val after = from.after?.let { text(it) } ?: 0
        FlatInInstallRow.startInInstallRow(to)
        FlatInInstallRow.addLabel(to, label)
        FlatInInstallRow.addChange(to, change)
        FlatInInstallRow.addBefore(to, before)
        FlatInInstallRow.addAfter(to, after)
        return FlatInInstallRow.endInInstallRow(to)
    }

    fun inInstallChanged(from: ChangedOfInstall): Int = when (from) {
        ChangedOfInstall.Added -> {
            FlatInInstallChanged.startInInstallChanged(to)
            FlatInInstallChanged.addVariant(to, FlatInInstallChangedVariant.Added)
            FlatInInstallChanged.endInInstallChanged(to)
        }
        ChangedOfInstall.Removed -> {
            FlatInInstallChanged.startInInstallChanged(to)
            FlatInInstallChanged.addVariant(to, FlatInInstallChangedVariant.Removed)
            FlatInInstallChanged.endInInstallChanged(to)
        }
        ChangedOfInstall.Changed -> {
            FlatInInstallChanged.startInInstallChanged(to)
            FlatInInstallChanged.addVariant(to, FlatInInstallChangedVariant.Changed)
            FlatInInstallChanged.endInInstallChanged(to)
        }
        is ChangedOfInstall.Other -> {
            val word = text(from.word)
            FlatInInstallChanged.startInInstallChanged(to)
            FlatInInstallChanged.addVariant(to, FlatInInstallChangedVariant.Other)
            FlatInInstallChanged.addWord(to, word)
            FlatInInstallChanged.endInInstallChanged(to)
        }
    }

    fun inInstallAccessChange(from: AccessChangeOfInstall): Int {
        val more = places(from.more) { inInstallMore(it) }
        FlatInInstallAccessChange.startInInstallAccessChange(to)
        FlatInInstallAccessChange.addMore(to, more)
        FlatInInstallAccessChange.addErasesValues(to, from.erasesValues)
        return FlatInInstallAccessChange.endInInstallAccessChange(to)
    }

    fun inInstallMore(from: MoreOfInstall): Int = when (from) {
        is MoreOfInstall.OperationAdded -> {
            val operation = inInstallAccessOperation(from.operation)
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.OperationAdded)
            FlatInInstallMore.addOperation(to, operation)
            FlatInInstallMore.endInInstallMore(to)
        }
        is MoreOfInstall.OperationMutates -> {
            val operation = inInstallAccessOperation(from.operation)
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.OperationMutates)
            FlatInInstallMore.addOperation(to, operation)
            FlatInInstallMore.endInInstallMore(to)
        }
        is MoreOfInstall.ModelSpend -> {
            val text = from.text?.let { inInstallProse(it) } ?: 0
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.ModelSpend)
            FlatInInstallMore.addText(to, text)
            FlatInInstallMore.endInInstallMore(to)
        }
        is MoreOfInstall.OperationSpends -> {
            val operation = inInstallAccessOperation(from.operation)
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.OperationSpends)
            FlatInInstallMore.addOperation(to, operation)
            FlatInInstallMore.endInInstallMore(to)
        }
        is MoreOfInstall.DelegateAdded -> {
            val operation = inInstallAccessOperation(from.operation)
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.DelegateAdded)
            FlatInInstallMore.addOperation(to, operation)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.AdditionalBoards -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.AdditionalBoards)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.ReadAdditionalBoards -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.ReadAdditionalBoards)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.AdditionalStatus -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.AdditionalStatus)
            FlatInInstallMore.endInInstallMore(to)
        }
        is MoreOfInstall.MoreFonsosPerRun -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.MoreFonsosPerRun)
            FlatInInstallMore.addMost(to, from.most)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.DifferentFonso -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.DifferentFonso)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.NewWorkspace -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.NewWorkspace)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.AllWorkspaces -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.AllWorkspaces)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.AdditionalSummaryRecipient -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.AdditionalSummaryRecipient)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.AdditionalRoom -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.AdditionalRoom)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.EndWaits -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.EndWaits)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.WakeForSummary -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.WakeForSummary)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.SummaryWithMessage -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.SummaryWithMessage)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.SilentSummary -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.SilentSummary)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.OwnerNotices -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.OwnerNotices)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.AttentionNotices -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.AttentionNotices)
            FlatInInstallMore.endInInstallMore(to)
        }
        is MoreOfInstall.BreakThrough -> {
            val recipient = inInstallRecipient(from.recipient)
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.BreakThrough)
            FlatInInstallMore.addRecipient(to, recipient)
            FlatInInstallMore.endInInstallMore(to)
        }
        is MoreOfInstall.RoomMentions -> {
            val room = text(from.room)
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.RoomMentions)
            FlatInInstallMore.addRoom(to, room)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.ReadFacts -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.ReadFacts)
            FlatInInstallMore.endInInstallMore(to)
        }
        is MoreOfInstall.FactsAbout -> {
            val recipient = inInstallRecipient(from.recipient)
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.FactsAbout)
            FlatInInstallMore.addRecipient(to, recipient)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.ReadFactsText -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.ReadFactsText)
            FlatInInstallMore.endInInstallMore(to)
        }
        is MoreOfInstall.Claim -> {
            val recipient = inInstallRecipient(from.recipient)
            val sourceKind = text(from.sourceKind)
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.Claim)
            FlatInInstallMore.addRecipient(to, recipient)
            FlatInInstallMore.addSourceKind(to, sourceKind)
            FlatInInstallMore.endInInstallMore(to)
        }
        is MoreOfInstall.FolderAdded -> {
            val folder = text(from.folder)
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.FolderAdded)
            FlatInInstallMore.addFolder(to, folder)
            FlatInInstallMore.endInInstallMore(to)
        }
        is MoreOfInstall.FolderWider -> {
            val folder = text(from.folder)
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.FolderWider)
            FlatInInstallMore.addFolder(to, folder)
            FlatInInstallMore.endInInstallMore(to)
        }
        is MoreOfInstall.FolderWrite -> {
            val folder = text(from.folder)
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.FolderWrite)
            FlatInInstallMore.addFolder(to, folder)
            FlatInInstallMore.endInInstallMore(to)
        }
        is MoreOfInstall.SiteAdded -> {
            val host = text(from.host)
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.SiteAdded)
            FlatInInstallMore.addHost(to, host)
            FlatInInstallMore.endInInstallMore(to)
        }
        is MoreOfInstall.SiteMethod -> {
            val host = text(from.host)
            val method = text(from.method)
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.SiteMethod)
            FlatInInstallMore.addHost(to, host)
            FlatInInstallMore.addMethod(to, method)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.KeyAdded -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.KeyAdded)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.KeyWider -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.KeyWider)
            FlatInInstallMore.endInInstallMore(to)
        }
        is MoreOfInstall.PrivateProvider -> {
            val provider = text(from.provider)
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.PrivateProvider)
            FlatInInstallMore.addProvider(to, provider)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.SpendingLimitRemoved -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.SpendingLimitRemoved)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.MoreSpendingPerRun -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.MoreSpendingPerRun)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.MoreSpending -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.MoreSpending)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.ShorterSpendingWindow -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.ShorterSpendingWindow)
            FlatInInstallMore.endInInstallMore(to)
        }
        is MoreOfInstall.EventTrigger -> {
            val source = text(from.source)
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.EventTrigger)
            FlatInInstallMore.addSource(to, source)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.TemplateSettingsChanged -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.TemplateSettingsChanged)
            FlatInInstallMore.endInInstallMore(to)
        }
        MoreOfInstall.TemplateChanged -> {
            FlatInInstallMore.startInInstallMore(to)
            FlatInInstallMore.addVariant(to, FlatInInstallMoreVariant.TemplateChanged)
            FlatInInstallMore.endInInstallMore(to)
        }
    }

    fun inInstallAccessOperation(from: AccessOperationOfInstall): Int {
        val service = text(from.service)
        val name = text(from.name)
        val text = from.text?.let { inInstallProse(it) } ?: 0
        FlatInInstallAccessOperation.startInInstallAccessOperation(to)
        FlatInInstallAccessOperation.addService(to, service)
        FlatInInstallAccessOperation.addName(to, name)
        FlatInInstallAccessOperation.addText(to, text)
        return FlatInInstallAccessOperation.endInInstallAccessOperation(to)
    }

    fun inInstallRecipient(from: RecipientOfInstall): Int = when (from) {
        RecipientOfInstall.Running -> {
            FlatInInstallRecipient.startInInstallRecipient(to)
            FlatInInstallRecipient.addVariant(to, FlatInInstallRecipientVariant.Running)
            FlatInInstallRecipient.endInInstallRecipient(to)
        }
        RecipientOfInstall.Audience -> {
            FlatInInstallRecipient.startInInstallRecipient(to)
            FlatInInstallRecipient.addVariant(to, FlatInInstallRecipientVariant.Audience)
            FlatInInstallRecipient.endInInstallRecipient(to)
        }
        is RecipientOfInstall.Named -> {
            val name = text(from.name)
            FlatInInstallRecipient.startInInstallRecipient(to)
            FlatInInstallRecipient.addVariant(to, FlatInInstallRecipientVariant.Named)
            FlatInInstallRecipient.addName(to, name)
            FlatInInstallRecipient.endInInstallRecipient(to)
        }
    }

    fun inInstallPlugin(from: PluginOfInstall): Int {
        val packageIt = text(from.`package`)
        val version = text(from.version)
        val service = from.service?.let { inInstallService(it) } ?: 0
        val scopes = places(from.scopes) { inInstallScopeRow(it) }
        val needs = places(from.needs) { inInstallNeed(it) }
        val warnings = places(from.warnings) { inInstallProse(it) }
        val update = from.update?.let { inInstallPluginUpdate(it) } ?: 0
        FlatInInstallPlugin.startInInstallPlugin(to)
        FlatInInstallPlugin.addPackageIt(to, packageIt)
        FlatInInstallPlugin.addVersion(to, version)
        FlatInInstallPlugin.addService(to, service)
        FlatInInstallPlugin.addScopes(to, scopes)
        FlatInInstallPlugin.addNeeds(to, needs)
        FlatInInstallPlugin.addWarnings(to, warnings)
        FlatInInstallPlugin.addUpdate(to, update)
        return FlatInInstallPlugin.endInInstallPlugin(to)
    }

    fun inInstallService(from: ServiceOfInstall): Int {
        val name = text(from.name)
        val address = text(from.address)
        val tools = inInstallTools(from.tools)
        val scopes = places(from.scopes) { inInstallScope(it) }
        FlatInInstallService.startInInstallService(to)
        FlatInInstallService.addName(to, name)
        FlatInInstallService.addAddress(to, address)
        FlatInInstallService.addTools(to, tools)
        FlatInInstallService.addScopes(to, scopes)
        return FlatInInstallService.endInInstallService(to)
    }

    fun inInstallTools(from: ToolsOfInstall): Int = when (from) {
        is ToolsOfInstall.Reviewed -> {
            FlatInInstallTools.startInInstallTools(to)
            FlatInInstallTools.addVariant(to, FlatInInstallToolsVariant.Reviewed)
            FlatInInstallTools.addReads(to, from.reads)
            FlatInInstallTools.addWrites(to, from.writes)
            FlatInInstallTools.endInInstallTools(to)
        }
        ToolsOfInstall.FromTheServer -> {
            FlatInInstallTools.startInInstallTools(to)
            FlatInInstallTools.addVariant(to, FlatInInstallToolsVariant.FromTheServer)
            FlatInInstallTools.endInInstallTools(to)
        }
        is ToolsOfInstall.Other -> {
            val word = text(from.word)
            FlatInInstallTools.startInInstallTools(to)
            FlatInInstallTools.addVariant(to, FlatInInstallToolsVariant.Other)
            FlatInInstallTools.addWord(to, word)
            FlatInInstallTools.endInInstallTools(to)
        }
    }

    fun inInstallScope(from: ScopeOfInstall): Int {
        val scope = text(from.scope)
        val label = from.label?.let { text(it) } ?: 0
        FlatInInstallScope.startInInstallScope(to)
        FlatInInstallScope.addScope(to, scope)
        FlatInInstallScope.addLabel(to, label)
        return FlatInInstallScope.endInInstallScope(to)
    }

    fun inInstallScopeRow(from: ScopeRowOfInstall): Int {
        val scope = inInstallScope(from.scope)
        FlatInInstallScopeRow.startInInstallScopeRow(to)
        FlatInInstallScopeRow.addScope(to, scope)
        from.mark?.let { present { FlatInInstallScopeRow.addMark(to, it.ordinal) } }
        return FlatInInstallScopeRow.endInInstallScopeRow(to)
    }

    fun inInstallNeed(from: NeedOfInstall): Int {
        val provider = text(from.provider)
        val address = from.address?.let { text(it) } ?: 0
        FlatInInstallNeed.startInInstallNeed(to)
        FlatInInstallNeed.addProvider(to, provider)
        FlatInInstallNeed.addAddress(to, address)
        return FlatInInstallNeed.endInInstallNeed(to)
    }

    fun inInstallPluginUpdate(from: PluginUpdateOfInstall): Int {
        val itsFrom = text(from.from)
        val rows = places(from.rows) { inInstallPluginRow(it) }
        FlatInInstallPluginUpdate.startInInstallPluginUpdate(to)
        FlatInInstallPluginUpdate.addFrom(to, itsFrom)
        FlatInInstallPluginUpdate.addKeepsAccess(to, from.keepsAccess)
        FlatInInstallPluginUpdate.addRows(to, rows)
        return FlatInInstallPluginUpdate.endInInstallPluginUpdate(to)
    }

    fun inInstallPluginRow(from: PluginRowOfInstall): Int = when (from) {
        is PluginRowOfInstall.ServiceAdded -> {
            val service = inInstallService(from.service)
            FlatInInstallPluginRow.startInInstallPluginRow(to)
            FlatInInstallPluginRow.addVariant(to, FlatInInstallPluginRowVariant.ServiceAdded)
            FlatInInstallPluginRow.addService(to, service)
            FlatInInstallPluginRow.endInInstallPluginRow(to)
        }
        is PluginRowOfInstall.ServiceRemoved -> {
            val service = inInstallService(from.service)
            FlatInInstallPluginRow.startInInstallPluginRow(to)
            FlatInInstallPluginRow.addVariant(to, FlatInInstallPluginRowVariant.ServiceRemoved)
            FlatInInstallPluginRow.addService(to, service)
            FlatInInstallPluginRow.endInInstallPluginRow(to)
        }
        is PluginRowOfInstall.Address -> {
            val before = text(from.before)
            val after = text(from.after)
            FlatInInstallPluginRow.startInInstallPluginRow(to)
            FlatInInstallPluginRow.addVariant(to, FlatInInstallPluginRowVariant.Address)
            FlatInInstallPluginRow.addBefore(to, before)
            FlatInInstallPluginRow.addAfter(to, after)
            FlatInInstallPluginRow.endInInstallPluginRow(to)
        }
        is PluginRowOfInstall.Tools -> {
            val before = text(from.before)
            val after = text(from.after)
            FlatInInstallPluginRow.startInInstallPluginRow(to)
            FlatInInstallPluginRow.addVariant(to, FlatInInstallPluginRowVariant.Tools)
            FlatInInstallPluginRow.addBefore(to, before)
            FlatInInstallPluginRow.addAfter(to, after)
            FlatInInstallPluginRow.endInInstallPluginRow(to)
        }
        is PluginRowOfInstall.SignIn -> {
            val signInBefore = from.before?.let { inInstallNeed(it) } ?: 0
            val signInAfter = from.after?.let { inInstallNeed(it) } ?: 0
            FlatInInstallPluginRow.startInInstallPluginRow(to)
            FlatInInstallPluginRow.addVariant(to, FlatInInstallPluginRowVariant.SignIn)
            FlatInInstallPluginRow.addSignInBefore(to, signInBefore)
            FlatInInstallPluginRow.addSignInAfter(to, signInAfter)
            FlatInInstallPluginRow.endInInstallPluginRow(to)
        }
        is PluginRowOfInstall.Action -> {
            val name = text(from.name)
            val change = inInstallChanged(from.change)
            val actionBefore = from.before?.let { inInstallPluginAction(it) } ?: 0
            val actionAfter = from.after?.let { inInstallPluginAction(it) } ?: 0
            val also = places(from.also) { text(it) }
            FlatInInstallPluginRow.startInInstallPluginRow(to)
            FlatInInstallPluginRow.addVariant(to, FlatInInstallPluginRowVariant.Action)
            FlatInInstallPluginRow.addName(to, name)
            FlatInInstallPluginRow.addChange(to, change)
            FlatInInstallPluginRow.addActionBefore(to, actionBefore)
            FlatInInstallPluginRow.addActionAfter(to, actionAfter)
            FlatInInstallPluginRow.addAlso(to, also)
            FlatInInstallPluginRow.endInInstallPluginRow(to)
        }
    }

    fun inInstallPluginAction(from: PluginActionOfInstall): Int {
        val risk = inInstallRisk(from.risk)
        val targets = places(from.targets) { text(it) }
        val title = from.title?.let { text(it) } ?: 0
        FlatInInstallPluginAction.startInInstallPluginAction(to)
        FlatInInstallPluginAction.addRisk(to, risk)
        FlatInInstallPluginAction.addAsksFirst(to, from.asksFirst)
        FlatInInstallPluginAction.addTargets(to, targets)
        FlatInInstallPluginAction.addTitle(to, title)
        FlatInInstallPluginAction.addSendsEmail(to, from.sendsEmail)
        FlatInInstallPluginAction.addIsUnavailable(to, from.isUnavailable)
        FlatInInstallPluginAction.addReturnsCredentials(to, from.returnsCredentials)
        FlatInInstallPluginAction.addHasLimitedInputs(to, from.hasLimitedInputs)
        return FlatInInstallPluginAction.endInInstallPluginAction(to)
    }

    fun inInstallRisk(from: RiskOfInstall): Int = when (from) {
        RiskOfInstall.Read -> {
            FlatInInstallRisk.startInInstallRisk(to)
            FlatInInstallRisk.addVariant(to, FlatInInstallRiskVariant.Read)
            FlatInInstallRisk.endInInstallRisk(to)
        }
        RiskOfInstall.Write -> {
            FlatInInstallRisk.startInInstallRisk(to)
            FlatInInstallRisk.addVariant(to, FlatInInstallRiskVariant.Write)
            FlatInInstallRisk.endInInstallRisk(to)
        }
        RiskOfInstall.Destructive -> {
            FlatInInstallRisk.startInInstallRisk(to)
            FlatInInstallRisk.addVariant(to, FlatInInstallRiskVariant.Destructive)
            FlatInInstallRisk.endInInstallRisk(to)
        }
        is RiskOfInstall.Other -> {
            val word = text(from.word)
            FlatInInstallRisk.startInInstallRisk(to)
            FlatInInstallRisk.addVariant(to, FlatInInstallRiskVariant.Other)
            FlatInInstallRisk.addWord(to, word)
            FlatInInstallRisk.endInInstallRisk(to)
        }
    }

    fun inInstallSignIn(from: SignInOfInstall): Int {
        val need = inInstallNeed(from.need)
        val reference = from.reference?.let { text(it) } ?: 0
        val neededBy = places(from.neededBy) { inInstallNeededBy(it) }
        FlatInInstallSignIn.startInInstallSignIn(to)
        FlatInInstallSignIn.addNeed(to, need)
        FlatInInstallSignIn.addReference(to, reference)
        FlatInInstallSignIn.addNeededBy(to, neededBy)
        return FlatInInstallSignIn.endInInstallSignIn(to)
    }

    fun inInstallNeededBy(from: NeededByOfInstall): Int {
        val packageIt = text(from.`package`)
        val version = text(from.version)
        val module = text(from.module)
        FlatInInstallNeededBy.startInInstallNeededBy(to)
        FlatInInstallNeededBy.addPackageIt(to, packageIt)
        FlatInInstallNeededBy.addVersion(to, version)
        FlatInInstallNeededBy.addModule(to, module)
        return FlatInInstallNeededBy.endInInstallNeededBy(to)
    }

    fun inInstallChoices(from: ChoicesOfInstall): Int {
        val key = text(from.key)
        val label = text(from.label)
        val note = from.note?.let { inInstallProse(it) } ?: 0
        val packages = places(from.packages) { pairOfTextAndText(it) }
        val kind = inInstallChoiceKind(from.kind)
        val options = places(from.options) { inInstallChoice(it) }
        FlatInInstallChoices.startInInstallChoices(to)
        FlatInInstallChoices.addKey(to, key)
        FlatInInstallChoices.addLabel(to, label)
        FlatInInstallChoices.addNote(to, note)
        FlatInInstallChoices.addPackages(to, packages)
        FlatInInstallChoices.addKind(to, kind)
        FlatInInstallChoices.addLeast(to, from.least)
        FlatInInstallChoices.addMost(to, from.most)
        FlatInInstallChoices.addOptions(to, options)
        return FlatInInstallChoices.endInInstallChoices(to)
    }

    fun inInstallChoiceKind(from: ChoiceKindOfInstall): Int = when (from) {
        is ChoiceKindOfInstall.Ability -> {
            val module = text(from.module)
            FlatInInstallChoiceKind.startInInstallChoiceKind(to)
            FlatInInstallChoiceKind.addVariant(to, FlatInInstallChoiceKindVariant.Ability)
            FlatInInstallChoiceKind.addModule(to, module)
            FlatInInstallChoiceKind.endInInstallChoiceKind(to)
        }
        ChoiceKindOfInstall.Destination -> {
            FlatInInstallChoiceKind.startInInstallChoiceKind(to)
            FlatInInstallChoiceKind.addVariant(to, FlatInInstallChoiceKindVariant.Destination)
            FlatInInstallChoiceKind.endInInstallChoiceKind(to)
        }
        ChoiceKindOfInstall.Fonsos -> {
            FlatInInstallChoiceKind.startInInstallChoiceKind(to)
            FlatInInstallChoiceKind.addVariant(to, FlatInInstallChoiceKindVariant.Fonsos)
            FlatInInstallChoiceKind.endInInstallChoiceKind(to)
        }
        is ChoiceKindOfInstall.Other -> {
            val word = text(from.word)
            FlatInInstallChoiceKind.startInInstallChoiceKind(to)
            FlatInInstallChoiceKind.addVariant(to, FlatInInstallChoiceKindVariant.Other)
            FlatInInstallChoiceKind.addWord(to, word)
            FlatInInstallChoiceKind.endInInstallChoiceKind(to)
        }
    }

    fun inInstallChoice(from: ChoiceOfInstall): Int {
        val id = text(from.id)
        val label = text(from.label)
        FlatInInstallChoice.startInInstallChoice(to)
        FlatInInstallChoice.addId(to, id)
        FlatInInstallChoice.addLabel(to, label)
        FlatInInstallChoice.addNeedsItsId(to, from.needsItsId)
        return FlatInInstallChoice.endInInstallChoice(to)
    }

    fun inInstallUpdate(from: UpdateOfInstall): Int {
        val files = places(from.files) { inInstallFiles(it) }
        val usedBy = from.usedBy?.let { inInstallUsedBy(it) } ?: 0
        FlatInInstallUpdate.startInInstallUpdate(to)
        FlatInInstallUpdate.addFiles(to, files)
        FlatInInstallUpdate.addUsedBy(to, usedBy)
        FlatInInstallUpdate.addAddsNoAccess(to, from.addsNoAccess)
        return FlatInInstallUpdate.endInInstallUpdate(to)
    }

    fun inInstallFiles(from: FilesOfInstall): Int {
        val packageIt = text(from.`package`)
        val before = inInstallArchive(from.before)
        val after = inInstallArchive(from.after)
        FlatInInstallFiles.startInInstallFiles(to)
        FlatInInstallFiles.addPackageIt(to, packageIt)
        FlatInInstallFiles.addBefore(to, before)
        FlatInInstallFiles.addAfter(to, after)
        FlatInInstallFiles.addCanBeCompared(to, from.canBeCompared)
        return FlatInInstallFiles.endInInstallFiles(to)
    }

    fun inInstallArchive(from: ArchiveOfInstall): Int {
        val version = text(from.version)
        val digest = text(from.digest)
        FlatInInstallArchive.startInInstallArchive(to)
        FlatInInstallArchive.addVersion(to, version)
        FlatInInstallArchive.addDigest(to, digest)
        return FlatInInstallArchive.endInInstallArchive(to)
    }

    fun inInstallUsedBy(from: UsedByOfInstall): Int {
        val users = places(from.users) { inInstallUser(it) }
        FlatInInstallUsedBy.startInInstallUsedBy(to)
        FlatInInstallUsedBy.addUsers(to, users)
        FlatInInstallUsedBy.addTotal(to, from.total)
        FlatInInstallUsedBy.addIsCut(to, from.isCut)
        return FlatInInstallUsedBy.endInInstallUsedBy(to)
    }

    fun inInstallUser(from: UserOfInstall): Int {
        val fonso = text(from.fonso)
        val packageIt = text(from.`package`)
        val detach = text(from.detach)
        FlatInInstallUser.startInInstallUser(to)
        FlatInInstallUser.addFonso(to, fonso)
        FlatInInstallUser.addPackageIt(to, packageIt)
        FlatInInstallUser.addDetach(to, detach)
        return FlatInInstallUser.endInInstallUser(to)
    }

    fun inInstallFlaw(from: FlawOfInstall): Int {
        val place = text(from.place)
        val wrong = inInstallWrong(from.wrong)
        FlatInInstallFlaw.startInInstallFlaw(to)
        FlatInInstallFlaw.addPlace(to, place)
        FlatInInstallFlaw.addWrong(to, wrong)
        return FlatInInstallFlaw.endInInstallFlaw(to)
    }

    fun inInstallWrong(from: WrongOfInstall): Int = when (from) {
        is WrongOfInstall.NotKnown -> {
            val word = from.word?.let { text(it) } ?: 0
            FlatInInstallWrong.startInInstallWrong(to)
            FlatInInstallWrong.addVariant(to, FlatInInstallWrongVariant.NotKnown)
            FlatInInstallWrong.addWord(to, word)
            FlatInInstallWrong.endInInstallWrong(to)
        }
        WrongOfInstall.NotReadable -> {
            FlatInInstallWrong.startInInstallWrong(to)
            FlatInInstallWrong.addVariant(to, FlatInInstallWrongVariant.NotReadable)
            FlatInInstallWrong.endInInstallWrong(to)
        }
        WrongOfInstall.Contradicts -> {
            FlatInInstallWrong.startInInstallWrong(to)
            FlatInInstallWrong.addVariant(to, FlatInInstallWrongVariant.Contradicts)
            FlatInInstallWrong.endInInstallWrong(to)
        }
        WrongOfInstall.Hidden -> {
            FlatInInstallWrong.startInInstallWrong(to)
            FlatInInstallWrong.addVariant(to, FlatInInstallWrongVariant.Hidden)
            FlatInInstallWrong.endInInstallWrong(to)
        }
    }

    fun inInstallChanges(from: ChangesOfInstall): Int {
        val before = inInstallReview(from.before)
        val packages = places(from.packages) { inInstallDifference(it) }
        FlatInInstallChanges.startInInstallChanges(to)
        FlatInInstallChanges.addBefore(to, before)
        FlatInInstallChanges.addPackages(to, packages)
        return FlatInInstallChanges.endInInstallChanges(to)
    }

    fun inInstallDifference(from: DifferenceOfInstall): Int {
        val packageIt = text(from.`package`)
        val aspects = ordinals(from.aspects) { it.ordinal }
        FlatInInstallDifference.startInInstallDifference(to)
        FlatInInstallDifference.addPackageIt(to, packageIt)
        FlatInInstallDifference.addAspects(to, aspects)
        return FlatInInstallDifference.endInInstallDifference(to)
    }

    fun inInstallChoosing(from: ChoosingOfInstall): Int {
        val list = text(from.list)
        val chosen = places(from.chosen) { text(it) }
        val onlyHere = places(from.onlyHere) { text(it) }
        FlatInInstallChoosing.startInInstallChoosing(to)
        FlatInInstallChoosing.addList(to, list)
        FlatInInstallChoosing.addChosen(to, chosen)
        FlatInInstallChoosing.addOnlyHere(to, onlyHere)
        return FlatInInstallChoosing.endInInstallChoosing(to)
    }

    fun inInstallAccessBox(from: AccessBoxOfInstall): Int {
        val packageIt = text(from.`package`)
        val title = inInstallProse(from.title)
        val more = places(from.more) { inInstallMore(it) }
        FlatInInstallAccessBox.startInInstallAccessBox(to)
        FlatInInstallAccessBox.addPackageIt(to, packageIt)
        FlatInInstallAccessBox.addTitle(to, title)
        FlatInInstallAccessBox.addMore(to, more)
        FlatInInstallAccessBox.addTicked(to, from.ticked)
        return FlatInInstallAccessBox.endInInstallAccessBox(to)
    }

    fun inInstallPermissions(from: PermissionsOfInstall): Int {
        FlatInInstallPermissions.startInInstallPermissions(to)
        FlatInInstallPermissions.addTicked(to, from.ticked)
        FlatInInstallPermissions.addMost(to, from.most)
        from.size?.let { present { FlatInInstallPermissions.addSize(to, it) } }
        FlatInInstallPermissions.addRoom(to, from.room)
        return FlatInInstallPermissions.endInInstallPermissions(to)
    }

    fun inInstallEnd(from: EndOfInstall): Int = when (from) {
        is EndOfInstall.At -> {
            FlatInInstallEnd.startInInstallEnd(to)
            FlatInInstallEnd.addVariant(to, FlatInInstallEndVariant.At)
            FlatInInstallEnd.addAt(to, from.at)
            FlatInInstallEnd.endInInstallEnd(to)
        }
        EndOfInstall.NotKnown -> {
            FlatInInstallEnd.startInInstallEnd(to)
            FlatInInstallEnd.addVariant(to, FlatInInstallEndVariant.NotKnown)
            FlatInInstallEnd.endInInstallEnd(to)
        }
    }

    fun inInstallNoYes(from: NoYesOfInstall): Int = when (from) {
        NoYesOfInstall.NoComputerName -> {
            FlatInInstallNoYes.startInInstallNoYes(to)
            FlatInInstallNoYes.addVariant(to, FlatInInstallNoYesVariant.NoComputerName)
            FlatInInstallNoYes.endInInstallNoYes(to)
        }
        NoYesOfInstall.NotWhatWasAsked -> {
            FlatInInstallNoYes.startInInstallNoYes(to)
            FlatInInstallNoYes.addVariant(to, FlatInInstallNoYesVariant.NotWhatWasAsked)
            FlatInInstallNoYes.endInInstallNoYes(to)
        }
        NoYesOfInstall.ForAProposal -> {
            FlatInInstallNoYes.startInInstallNoYes(to)
            FlatInInstallNoYes.addVariant(to, FlatInInstallNoYesVariant.ForAProposal)
            FlatInInstallNoYes.endInInstallNoYes(to)
        }
        is NoYesOfInstall.UpdateTheApp -> {
            FlatInInstallNoYes.startInInstallNoYes(to)
            FlatInInstallNoYes.addVariant(to, FlatInInstallNoYesVariant.UpdateTheApp)
            FlatInInstallNoYes.addPlaces(to, from.places)
            FlatInInstallNoYes.endInInstallNoYes(to)
        }
        is NoYesOfInstall.NotClear -> {
            FlatInInstallNoYes.startInInstallNoYes(to)
            FlatInInstallNoYes.addVariant(to, FlatInInstallNoYesVariant.NotClear)
            FlatInInstallNoYes.addPlaces(to, from.places)
            FlatInInstallNoYes.endInInstallNoYes(to)
        }
        is NoYesOfInstall.Hidden -> {
            FlatInInstallNoYes.startInInstallNoYes(to)
            FlatInInstallNoYes.addVariant(to, FlatInInstallNoYesVariant.Hidden)
            FlatInInstallNoYes.addPlaces(to, from.places)
            FlatInInstallNoYes.endInInstallNoYes(to)
        }
        is NoYesOfInstall.Incomplete -> {
            FlatInInstallNoYes.startInInstallNoYes(to)
            FlatInInstallNoYes.addVariant(to, FlatInInstallNoYesVariant.Incomplete)
            FlatInInstallNoYes.addPackages(to, from.packages)
            FlatInInstallNoYes.endInInstallNoYes(to)
        }
        is NoYesOfInstall.FlowUpdate -> {
            val packageIt = text(from.`package`)
            FlatInInstallNoYes.startInInstallNoYes(to)
            FlatInInstallNoYes.addVariant(to, FlatInInstallNoYesVariant.FlowUpdate)
            FlatInInstallNoYes.addPackageIt(to, packageIt)
            FlatInInstallNoYes.addWhy(to, from.why.ordinal)
            FlatInInstallNoYes.endInInstallNoYes(to)
        }
        NoYesOfInstall.AllowMoreAccess -> {
            FlatInInstallNoYes.startInInstallNoYes(to)
            FlatInInstallNoYes.addVariant(to, FlatInInstallNoYesVariant.AllowMoreAccess)
            FlatInInstallNoYes.endInInstallNoYes(to)
        }
        NoYesOfInstall.Expired -> {
            FlatInInstallNoYes.startInInstallNoYes(to)
            FlatInInstallNoYes.addVariant(to, FlatInInstallNoYesVariant.Expired)
            FlatInInstallNoYes.endInInstallNoYes(to)
        }
        NoYesOfInstall.ReadingTicks -> {
            FlatInInstallNoYes.startInInstallNoYes(to)
            FlatInInstallNoYes.addVariant(to, FlatInInstallNoYesVariant.ReadingTicks)
            FlatInInstallNoYes.endInInstallNoYes(to)
        }
        NoYesOfInstall.TicksNotRead -> {
            FlatInInstallNoYes.startInInstallNoYes(to)
            FlatInInstallNoYes.addVariant(to, FlatInInstallNoYesVariant.TicksNotRead)
            FlatInInstallNoYes.endInInstallNoYes(to)
        }
        is NoYesOfInstall.CannotSign -> {
            val pale = all.approval.inApprovalPale(from.pale)
            FlatInInstallNoYes.startInInstallNoYes(to)
            FlatInInstallNoYes.addVariant(to, FlatInInstallNoYesVariant.CannotSign)
            FlatInInstallNoYes.addPale(to, pale)
            FlatInInstallNoYes.endInInstallNoYes(to)
        }
        NoYesOfInstall.TooLarge -> {
            FlatInInstallNoYes.startInInstallNoYes(to)
            FlatInInstallNoYes.addVariant(to, FlatInInstallNoYesVariant.TooLarge)
            FlatInInstallNoYes.endInInstallNoYes(to)
        }
        is NoYesOfInstall.Choose -> {
            val list = text(from.list)
            FlatInInstallNoYes.startInInstallNoYes(to)
            FlatInInstallNoYes.addVariant(to, FlatInInstallNoYesVariant.Choose)
            FlatInInstallNoYes.addList(to, list)
            FlatInInstallNoYes.addLeast(to, from.least)
            FlatInInstallNoYes.addMost(to, from.most)
            FlatInInstallNoYes.addChosen(to, from.chosen)
            FlatInInstallNoYes.endInInstallNoYes(to)
        }
    }

    fun inInstallTextPage(from: TextPageOfInstall): Int {
        val of = inInstallTextOf(from.of)
        val state = inInstallTextState(from.state)
        FlatInInstallTextPage.startInInstallTextPage(to)
        FlatInInstallTextPage.addId(to, from.id.number)
        FlatInInstallTextPage.addOf(to, of)
        FlatInInstallTextPage.addState(to, state)
        return FlatInInstallTextPage.endInInstallTextPage(to)
    }

    fun inInstallTextOf(from: TextOfOfInstall): Int = when (from) {
        is TextOfOfInstall.Source -> {
            val packageIt = text(from.`package`)
            FlatInInstallTextOf.startInInstallTextOf(to)
            FlatInInstallTextOf.addVariant(to, FlatInInstallTextOfVariant.Source)
            FlatInInstallTextOf.addPackageIt(to, packageIt)
            FlatInInstallTextOf.endInInstallTextOf(to)
        }
        is TextOfOfInstall.Files -> {
            val packageIt = text(from.`package`)
            FlatInInstallTextOf.startInInstallTextOf(to)
            FlatInInstallTextOf.addVariant(to, FlatInInstallTextOfVariant.Files)
            FlatInInstallTextOf.addPackageIt(to, packageIt)
            FlatInInstallTextOf.endInInstallTextOf(to)
        }
    }

    fun inInstallTextState(from: TextStateOfInstall): Int = when (from) {
        is TextStateOfInstall.Loading -> {
            FlatInInstallTextState.startInInstallTextState(to)
            FlatInInstallTextState.addVariant(to, FlatInInstallTextStateVariant.Loading)
            FlatInInstallTextState.addHere(to, from.here)
            FlatInInstallTextState.addOf(to, from.of)
            FlatInInstallTextState.endInInstallTextState(to)
        }
        TextStateOfInstall.Ready -> {
            FlatInInstallTextState.startInInstallTextState(to)
            FlatInInstallTextState.addVariant(to, FlatInInstallTextStateVariant.Ready)
            FlatInInstallTextState.endInInstallTextState(to)
        }
        TextStateOfInstall.Failed -> {
            FlatInInstallTextState.startInInstallTextState(to)
            FlatInInstallTextState.addVariant(to, FlatInInstallTextStateVariant.Failed)
            FlatInInstallTextState.endInInstallTextState(to)
        }
    }

    fun inInstallLine(from: LineOfInstall): Int = when (from) {
        LineOfInstall.ReviewChanged -> {
            FlatInInstallLine.startInInstallLine(to)
            FlatInInstallLine.addVariant(to, FlatInInstallLineVariant.ReviewChanged)
            FlatInInstallLine.endInInstallLine(to)
        }
        is LineOfInstall.NotSent -> {
            FlatInInstallLine.startInInstallLine(to)
            FlatInInstallLine.addVariant(to, FlatInInstallLineVariant.NotSent)
            FlatInInstallLine.addNotSent(to, from.notSent.ordinal)
            FlatInInstallLine.endInInstallLine(to)
        }
        LineOfInstall.NoAnswer -> {
            FlatInInstallLine.startInInstallLine(to)
            FlatInInstallLine.addVariant(to, FlatInInstallLineVariant.NoAnswer)
            FlatInInstallLine.endInInstallLine(to)
        }
        LineOfInstall.PermissionsChanged -> {
            FlatInInstallLine.startInInstallLine(to)
            FlatInInstallLine.addVariant(to, FlatInInstallLineVariant.PermissionsChanged)
            FlatInInstallLine.endInInstallLine(to)
        }
        LineOfInstall.NothingApproved -> {
            FlatInInstallLine.startInInstallLine(to)
            FlatInInstallLine.addVariant(to, FlatInInstallLineVariant.NothingApproved)
            FlatInInstallLine.endInInstallLine(to)
        }
        is LineOfInstall.NoCheck -> {
            FlatInInstallLine.startInInstallLine(to)
            FlatInInstallLine.addVariant(to, FlatInInstallLineVariant.NoCheck)
            FlatInInstallLine.addWhy(to, from.why.ordinal)
            FlatInInstallLine.endInInstallLine(to)
        }
        is LineOfInstall.Signed -> {
            val line = all.approval.inApprovalSignedLine(from.line)
            FlatInInstallLine.startInInstallLine(to)
            FlatInInstallLine.addVariant(to, FlatInInstallLineVariant.Signed)
            FlatInInstallLine.addLine(to, line)
            FlatInInstallLine.endInInstallLine(to)
        }
    }

    fun inInstallText(from: TextOfInstall): Int {
        val of = inInstallTextOf(from.of)
        val content = inInstallTextContent(from.content)
        FlatInInstallText.startInInstallText(to)
        FlatInInstallText.addId(to, from.id.number)
        FlatInInstallText.addOf(to, of)
        FlatInInstallText.addContent(to, content)
        return FlatInInstallText.endInInstallText(to)
    }

    fun inInstallTextContent(from: TextContentOfInstall): Int = when (from) {
        is TextContentOfInstall.Source -> {
            val language = text(from.language)
            val text = inInstallProse(from.text)
            FlatInInstallTextContent.startInInstallTextContent(to)
            FlatInInstallTextContent.addVariant(to, FlatInInstallTextContentVariant.Source)
            FlatInInstallTextContent.addLanguage(to, language)
            FlatInInstallTextContent.addText(to, text)
            FlatInInstallTextContent.endInInstallTextContent(to)
        }
        is TextContentOfInstall.Files -> {
            val comparison = inInstallComparison(from.comparison)
            FlatInInstallTextContent.startInInstallTextContent(to)
            FlatInInstallTextContent.addVariant(to, FlatInInstallTextContentVariant.Files)
            FlatInInstallTextContent.addComparison(to, comparison)
            FlatInInstallTextContent.endInInstallTextContent(to)
        }
    }

    fun inInstallComparison(from: ComparisonOfInstall): Int {
        val files = places(from.files) { inInstallFileChange(it) }
        val usedBy = from.usedBy?.let { inInstallUsedBy(it) } ?: 0
        FlatInInstallComparison.startInInstallComparison(to)
        FlatInInstallComparison.addFiles(to, files)
        FlatInInstallComparison.addFilesAreCut(to, from.filesAreCut)
        FlatInInstallComparison.addUsedBy(to, usedBy)
        return FlatInInstallComparison.endInInstallComparison(to)
    }

    fun inInstallFileChange(from: FileChangeOfInstall): Int {
        val path = text(from.path)
        val change = inInstallChanged(from.change)
        val before = from.before?.let { inInstallFileState(it) } ?: 0
        val after = from.after?.let { inInstallFileState(it) } ?: 0
        val lines = from.lines?.let { inInstallProse(it) } ?: 0
        FlatInInstallFileChange.startInInstallFileChange(to)
        FlatInInstallFileChange.addPath(to, path)
        FlatInInstallFileChange.addChange(to, change)
        FlatInInstallFileChange.addBefore(to, before)
        FlatInInstallFileChange.addAfter(to, after)
        FlatInInstallFileChange.addLines(to, lines)
        return FlatInInstallFileChange.endInInstallFileChange(to)
    }

    fun inInstallFileState(from: FileStateOfInstall): Int {
        val digest = text(from.digest)
        FlatInInstallFileState.startInInstallFileState(to)
        FlatInInstallFileState.addBytes(to, from.bytes)
        FlatInInstallFileState.addDigest(to, digest)
        return FlatInInstallFileState.endInInstallFileState(to)
    }

    private fun pairOfInInstallComputerAndInInstallHere(from: Pair<ComputerOfInstall, HereOfInstall>): Int {
        val first = inInstallComputer(from.first)
        val second = inInstallHere(from.second)
        FlatPairOfInInstallComputerAndInInstallHere.startPairOfInInstallComputerAndInInstallHere(to)
        FlatPairOfInInstallComputerAndInInstallHere.addFirst(to, first)
        FlatPairOfInInstallComputerAndInInstallHere.addSecond(to, second)
        return FlatPairOfInInstallComputerAndInInstallHere.endPairOfInInstallComputerAndInInstallHere(to)
    }

    private fun pairOfTextAndText(from: Pair<String, String>): Int {
        val first = text(from.first)
        val second = text(from.second)
        FlatPairOfTextAndText.startPairOfTextAndText(to)
        FlatPairOfTextAndText.addFirst(to, first)
        FlatPairOfTextAndText.addSecond(to, second)
        return FlatPairOfTextAndText.endPairOfTextAndText(to)
    }
}
