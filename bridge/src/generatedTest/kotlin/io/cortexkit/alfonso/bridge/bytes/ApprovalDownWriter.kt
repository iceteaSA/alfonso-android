// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.approval.At as AtOfApproval
import io.cortexkit.alfonso.bridge.approval.Author as AuthorOfApproval
import io.cortexkit.alfonso.bridge.approval.CardText as CardTextOfApproval
import io.cortexkit.alfonso.bridge.approval.Change as ChangeOfApproval
import io.cortexkit.alfonso.bridge.approval.ChangeRow as ChangeRowOfApproval
import io.cortexkit.alfonso.bridge.approval.ChangeWords as ChangeWordsOfApproval
import io.cortexkit.alfonso.bridge.approval.ChangedBy as ChangedByOfApproval
import io.cortexkit.alfonso.bridge.approval.Check as CheckOfApproval
import io.cortexkit.alfonso.bridge.approval.CheckAbout as CheckAboutOfApproval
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
import io.cortexkit.alfonso.bridge.approval.FolderChoice as FolderChoiceOfApproval
import io.cortexkit.alfonso.bridge.approval.Fonso as FonsoOfApproval
import io.cortexkit.alfonso.bridge.approval.ForGood as ForGoodOfApproval
import io.cortexkit.alfonso.bridge.approval.GlanceAsker as GlanceAskerOfApproval
import io.cortexkit.alfonso.bridge.approval.GlanceLine as GlanceLineOfApproval
import io.cortexkit.alfonso.bridge.approval.Kind as KindOfApproval
import io.cortexkit.alfonso.bridge.approval.Labeled as LabeledOfApproval
import io.cortexkit.alfonso.bridge.approval.LeftOut as LeftOutOfApproval
import io.cortexkit.alfonso.bridge.approval.Line as LineOfApproval
import io.cortexkit.alfonso.bridge.approval.Media as MediaOfApproval
import io.cortexkit.alfonso.bridge.approval.MediaLimit as MediaLimitOfApproval
import io.cortexkit.alfonso.bridge.approval.MediaRule as MediaRuleOfApproval
import io.cortexkit.alfonso.bridge.approval.NoYes as NoYesOfApproval
import io.cortexkit.alfonso.bridge.approval.NotHere as NotHereOfApproval
import io.cortexkit.alfonso.bridge.approval.Offer as OfferOfApproval
import io.cortexkit.alfonso.bridge.approval.OpenedText as OpenedTextOfApproval
import io.cortexkit.alfonso.bridge.approval.Outcome as OutcomeOfApproval
import io.cortexkit.alfonso.bridge.approval.Page as PageOfApproval
import io.cortexkit.alfonso.bridge.approval.Pale as PaleOfApproval
import io.cortexkit.alfonso.bridge.approval.Paragraph as ParagraphOfApproval
import io.cortexkit.alfonso.bridge.approval.Part as PartOfApproval
import io.cortexkit.alfonso.bridge.approval.PathStep as PathStepOfApproval
import io.cortexkit.alfonso.bridge.approval.Place as PlaceOfApproval
import io.cortexkit.alfonso.bridge.approval.Programs as ProgramsOfApproval
import io.cortexkit.alfonso.bridge.approval.Rows as RowsOfApproval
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
import io.cortexkit.alfonso.bridge.approval.TextIs as TextIsOfApproval
import io.cortexkit.alfonso.bridge.approval.Thing as ThingOfApproval
import io.cortexkit.alfonso.bridge.approval.Ticked as TickedOfApproval
import io.cortexkit.alfonso.bridge.approval.TicksAllow as TicksAllowOfApproval
import io.cortexkit.alfonso.bridge.approval.ToRead as ToReadOfApproval
import io.cortexkit.alfonso.bridge.approval.Tool as ToolOfApproval
import io.cortexkit.alfonso.bridge.approval.VaultPlace as VaultPlaceOfApproval
import io.cortexkit.alfonso.bridge.approval.What as WhatOfApproval
import io.cortexkit.alfonso.bridge.approval.Who as WhoOfApproval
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

/** Each function puts one value into the buffer and returns its place there. */
internal class ApprovalDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inApprovalCheck(from: CheckOfApproval): Int {
        val question = inApprovalCardText(from.question)
        val who = inApprovalWho(from.who)
        val place = inApprovalPlace(from.place)
        val option = inApprovalCardText(from.option)
        val about = inApprovalCheckAbout(from.about)
        FlatInApprovalCheck.startInApprovalCheck(to)
        FlatInApprovalCheck.addQuestion(to, question)
        FlatInApprovalCheck.addWho(to, who)
        FlatInApprovalCheck.addPlace(to, place)
        FlatInApprovalCheck.addOption(to, option)
        FlatInApprovalCheck.addAbout(to, about)
        return FlatInApprovalCheck.endInApprovalCheck(to)
    }

    fun inApprovalCardText(from: CardTextOfApproval): Int {
        val text = text(from.text)
        val at = inApprovalAt(from.at)
        FlatInApprovalCardText.startInApprovalCardText(to)
        FlatInApprovalCardText.addText(to, text)
        FlatInApprovalCardText.addAt(to, at)
        return FlatInApprovalCardText.endInApprovalCardText(to)
    }

    fun inApprovalAt(from: AtOfApproval): Int = when (from) {
        is AtOfApproval.Card -> {
            val path = text(from.path)
            FlatInApprovalAt.startInApprovalAt(to)
            FlatInApprovalAt.addVariant(to, FlatInApprovalAtVariant.Card)
            FlatInApprovalAt.addPath(to, path)
            FlatInApprovalAt.endInApprovalAt(to)
        }
        AtOfApproval.Piece -> {
            FlatInApprovalAt.startInApprovalAt(to)
            FlatInApprovalAt.addVariant(to, FlatInApprovalAtVariant.Piece)
            FlatInApprovalAt.endInApprovalAt(to)
        }
        AtOfApproval.AsWritten -> {
            FlatInApprovalAt.startInApprovalAt(to)
            FlatInApprovalAt.addVariant(to, FlatInApprovalAtVariant.AsWritten)
            FlatInApprovalAt.endInApprovalAt(to)
        }
    }

    fun inApprovalWho(from: WhoOfApproval): Int = when (from) {
        is WhoOfApproval.Fonso -> {
            val fonso = inApprovalFonso(from.fonso)
            FlatInApprovalWho.startInApprovalWho(to)
            FlatInApprovalWho.addVariant(to, FlatInApprovalWhoVariant.Fonso)
            FlatInApprovalWho.addFonso(to, fonso)
            FlatInApprovalWho.endInApprovalWho(to)
        }
        is WhoOfApproval.Worker -> {
            val of = inApprovalFonso(from.of)
            val title = from.title?.let { inApprovalCardText(it) } ?: 0
            FlatInApprovalWho.startInApprovalWho(to)
            FlatInApprovalWho.addVariant(to, FlatInApprovalWhoVariant.Worker)
            FlatInApprovalWho.addOf(to, of)
            FlatInApprovalWho.addTitle(to, title)
            FlatInApprovalWho.endInApprovalWho(to)
        }
        is WhoOfApproval.QuickSession -> {
            val project = from.project?.let { inApprovalCardText(it) } ?: 0
            FlatInApprovalWho.startInApprovalWho(to)
            FlatInApprovalWho.addVariant(to, FlatInApprovalWhoVariant.QuickSession)
            FlatInApprovalWho.addProject(to, project)
            FlatInApprovalWho.endInApprovalWho(to)
        }
        is WhoOfApproval.Program -> {
            val text = inApprovalCardText(from.text)
            FlatInApprovalWho.startInApprovalWho(to)
            FlatInApprovalWho.addVariant(to, FlatInApprovalWhoVariant.Program)
            FlatInApprovalWho.addText(to, text)
            FlatInApprovalWho.endInApprovalWho(to)
        }
        WhoOfApproval.NotNamed -> {
            FlatInApprovalWho.startInApprovalWho(to)
            FlatInApprovalWho.addVariant(to, FlatInApprovalWhoVariant.NotNamed)
            FlatInApprovalWho.endInApprovalWho(to)
        }
    }

    fun inApprovalFonso(from: FonsoOfApproval): Int {
        val id = text(from.id)
        val name = from.name?.let { text(it) } ?: 0
        FlatInApprovalFonso.startInApprovalFonso(to)
        FlatInApprovalFonso.addId(to, id)
        FlatInApprovalFonso.addName(to, name)
        FlatInApprovalFonso.addNeedsId(to, from.needsId)
        return FlatInApprovalFonso.endInApprovalFonso(to)
    }

    fun inApprovalPlace(from: PlaceOfApproval): Int = when (from) {
        is PlaceOfApproval.On -> {
            val computer = text(from.computer)
            FlatInApprovalPlace.startInApprovalPlace(to)
            FlatInApprovalPlace.addVariant(to, FlatInApprovalPlaceVariant.On)
            FlatInApprovalPlace.addComputer(to, computer)
            FlatInApprovalPlace.endInApprovalPlace(to)
        }
        is PlaceOfApproval.EveryComputer -> {
            val askedOn = text(from.askedOn)
            FlatInApprovalPlace.startInApprovalPlace(to)
            FlatInApprovalPlace.addVariant(to, FlatInApprovalPlaceVariant.EveryComputer)
            FlatInApprovalPlace.addAskedOn(to, askedOn)
            FlatInApprovalPlace.endInApprovalPlace(to)
        }
    }

    fun inApprovalCheckAbout(from: CheckAboutOfApproval): Int = when (from) {
        CheckAboutOfApproval.TheCard -> {
            FlatInApprovalCheckAbout.startInApprovalCheckAbout(to)
            FlatInApprovalCheckAbout.addVariant(to, FlatInApprovalCheckAboutVariant.TheCard)
            FlatInApprovalCheckAbout.endInApprovalCheckAbout(to)
        }
        is CheckAboutOfApproval.Programs -> {
            FlatInApprovalCheckAbout.startInApprovalCheckAbout(to)
            FlatInApprovalCheckAbout.addVariant(to, FlatInApprovalCheckAboutVariant.Programs)
            FlatInApprovalCheckAbout.addWithWorktrees(to, from.withWorktrees)
            FlatInApprovalCheckAbout.endInApprovalCheckAbout(to)
        }
    }

    fun inApprovalGlanceLine(from: GlanceLineOfApproval): Int = when (from) {
        is GlanceLineOfApproval.Question -> {
            val question = inApprovalCardText(from.question)
            FlatInApprovalGlanceLine.startInApprovalGlanceLine(to)
            FlatInApprovalGlanceLine.addVariant(to, FlatInApprovalGlanceLineVariant.Question)
            FlatInApprovalGlanceLine.addQuestion(to, question)
            FlatInApprovalGlanceLine.endInApprovalGlanceLine(to)
        }
        GlanceLineOfApproval.Sandbox -> {
            FlatInApprovalGlanceLine.startInApprovalGlanceLine(to)
            FlatInApprovalGlanceLine.addVariant(to, FlatInApprovalGlanceLineVariant.Sandbox)
            FlatInApprovalGlanceLine.endInApprovalGlanceLine(to)
        }
        GlanceLineOfApproval.Spending -> {
            FlatInApprovalGlanceLine.startInApprovalGlanceLine(to)
            FlatInApprovalGlanceLine.addVariant(to, FlatInApprovalGlanceLineVariant.Spending)
            FlatInApprovalGlanceLine.endInApprovalGlanceLine(to)
        }
        is GlanceLineOfApproval.Media -> {
            val output = inApprovalCardText(from.output)
            FlatInApprovalGlanceLine.startInApprovalGlanceLine(to)
            FlatInApprovalGlanceLine.addVariant(to, FlatInApprovalGlanceLineVariant.Media)
            FlatInApprovalGlanceLine.addKind(to, from.kind.ordinal)
            FlatInApprovalGlanceLine.addOutput(to, output)
            FlatInApprovalGlanceLine.addEstimateNanos(to, from.estimateNanos)
            from.reservationNanos?.let { present { FlatInApprovalGlanceLine.addReservationNanos(to, it) } }
            FlatInApprovalGlanceLine.endInApprovalGlanceLine(to)
        }
        is GlanceLineOfApproval.Permission -> {
            FlatInApprovalGlanceLine.startInApprovalGlanceLine(to)
            FlatInApprovalGlanceLine.addVariant(to, FlatInApprovalGlanceLineVariant.Permission)
            FlatInApprovalGlanceLine.addDecision(to, from.decision.ordinal)
            FlatInApprovalGlanceLine.addCount(to, from.count)
            FlatInApprovalGlanceLine.endInApprovalGlanceLine(to)
        }
        is GlanceLineOfApproval.Secret -> {
            val secret = inApprovalSecretGlance(from.secret)
            FlatInApprovalGlanceLine.startInApprovalGlanceLine(to)
            FlatInApprovalGlanceLine.addVariant(to, FlatInApprovalGlanceLineVariant.Secret)
            FlatInApprovalGlanceLine.addSecret(to, secret)
            FlatInApprovalGlanceLine.endInApprovalGlanceLine(to)
        }
        GlanceLineOfApproval.Settings -> {
            FlatInApprovalGlanceLine.startInApprovalGlanceLine(to)
            FlatInApprovalGlanceLine.addVariant(to, FlatInApprovalGlanceLineVariant.Settings)
            FlatInApprovalGlanceLine.endInApprovalGlanceLine(to)
        }
        is GlanceLineOfApproval.Install -> {
            val flow = text(from.flow)
            FlatInApprovalGlanceLine.startInApprovalGlanceLine(to)
            FlatInApprovalGlanceLine.addVariant(to, FlatInApprovalGlanceLineVariant.Install)
            FlatInApprovalGlanceLine.addFlow(to, flow)
            FlatInApprovalGlanceLine.endInApprovalGlanceLine(to)
        }
        is GlanceLineOfApproval.VaultAccess -> {
            val who = all.signed.inSignedWho(from.who)
            FlatInApprovalGlanceLine.startInApprovalGlanceLine(to)
            FlatInApprovalGlanceLine.addVariant(to, FlatInApprovalGlanceLineVariant.VaultAccess)
            FlatInApprovalGlanceLine.addWho(to, who)
            FlatInApprovalGlanceLine.addNewPlugin(to, from.newPlugin)
            FlatInApprovalGlanceLine.endInApprovalGlanceLine(to)
        }
        is GlanceLineOfApproval.RecoveryTransfer -> {
            val transferNames = all.signed.inSignedTransferNames(from.transferNames)
            FlatInApprovalGlanceLine.startInApprovalGlanceLine(to)
            FlatInApprovalGlanceLine.addVariant(to, FlatInApprovalGlanceLineVariant.RecoveryTransfer)
            FlatInApprovalGlanceLine.addTransferNames(to, transferNames)
            FlatInApprovalGlanceLine.endInApprovalGlanceLine(to)
        }
        GlanceLineOfApproval.RecoveryFile -> {
            FlatInApprovalGlanceLine.startInApprovalGlanceLine(to)
            FlatInApprovalGlanceLine.addVariant(to, FlatInApprovalGlanceLineVariant.RecoveryFile)
            FlatInApprovalGlanceLine.endInApprovalGlanceLine(to)
        }
        GlanceLineOfApproval.Unreadable -> {
            FlatInApprovalGlanceLine.startInApprovalGlanceLine(to)
            FlatInApprovalGlanceLine.addVariant(to, FlatInApprovalGlanceLineVariant.Unreadable)
            FlatInApprovalGlanceLine.endInApprovalGlanceLine(to)
        }
    }

    fun inApprovalSecretGlance(from: SecretGlanceOfApproval): Int = when (from) {
        is SecretGlanceOfApproval.Use -> {
            FlatInApprovalSecretGlance.startInApprovalSecretGlance(to)
            FlatInApprovalSecretGlance.addVariant(to, FlatInApprovalSecretGlanceVariant.Use)
            FlatInApprovalSecretGlance.addCount(to, from.count)
            FlatInApprovalSecretGlance.endInApprovalSecretGlance(to)
        }
        is SecretGlanceOfApproval.Login -> {
            val name = text(from.name)
            val origins = places(from.origins) { text(it) }
            FlatInApprovalSecretGlance.startInApprovalSecretGlance(to)
            FlatInApprovalSecretGlance.addVariant(to, FlatInApprovalSecretGlanceVariant.Login)
            FlatInApprovalSecretGlance.addName(to, name)
            FlatInApprovalSecretGlance.addOrigins(to, origins)
            FlatInApprovalSecretGlance.endInApprovalSecretGlance(to)
        }
        is SecretGlanceOfApproval.Sudo -> {
            val user = text(from.user)
            FlatInApprovalSecretGlance.startInApprovalSecretGlance(to)
            FlatInApprovalSecretGlance.addVariant(to, FlatInApprovalSecretGlanceVariant.Sudo)
            FlatInApprovalSecretGlance.addUser(to, user)
            FlatInApprovalSecretGlance.endInApprovalSecretGlance(to)
        }
        is SecretGlanceOfApproval.Ssh -> {
            val host = text(from.host)
            FlatInApprovalSecretGlance.startInApprovalSecretGlance(to)
            FlatInApprovalSecretGlance.addVariant(to, FlatInApprovalSecretGlanceVariant.Ssh)
            FlatInApprovalSecretGlance.addHost(to, host)
            FlatInApprovalSecretGlance.endInApprovalSecretGlance(to)
        }
        is SecretGlanceOfApproval.Program -> {
            val program = text(from.program)
            val part = all.signed.inSignedPart(from.part)
            val fonso = from.fonso?.let { all.signed.inSignedNamed(it) } ?: 0
            FlatInApprovalSecretGlance.startInApprovalSecretGlance(to)
            FlatInApprovalSecretGlance.addVariant(to, FlatInApprovalSecretGlanceVariant.Program)
            FlatInApprovalSecretGlance.addProgram(to, program)
            FlatInApprovalSecretGlance.addPart(to, part)
            FlatInApprovalSecretGlance.addFonso(to, fonso)
            FlatInApprovalSecretGlance.endInApprovalSecretGlance(to)
        }
    }

    fun inApprovalGlanceAsker(from: GlanceAskerOfApproval): Int = when (from) {
        is GlanceAskerOfApproval.Person -> {
            val person = inApprovalWho(from.person)
            FlatInApprovalGlanceAsker.startInApprovalGlanceAsker(to)
            FlatInApprovalGlanceAsker.addVariant(to, FlatInApprovalGlanceAskerVariant.Person)
            FlatInApprovalGlanceAsker.addPerson(to, person)
            FlatInApprovalGlanceAsker.endInApprovalGlanceAsker(to)
        }
        is GlanceAskerOfApproval.Issuer -> {
            val module = text(from.module)
            FlatInApprovalGlanceAsker.startInApprovalGlanceAsker(to)
            FlatInApprovalGlanceAsker.addVariant(to, FlatInApprovalGlanceAskerVariant.Issuer)
            FlatInApprovalGlanceAsker.addModule(to, module)
            FlatInApprovalGlanceAsker.endInApprovalGlanceAsker(to)
        }
        GlanceAskerOfApproval.Computer -> {
            FlatInApprovalGlanceAsker.startInApprovalGlanceAsker(to)
            FlatInApprovalGlanceAsker.addVariant(to, FlatInApprovalGlanceAskerVariant.Computer)
            FlatInApprovalGlanceAsker.endInApprovalGlanceAsker(to)
        }
        GlanceAskerOfApproval.ApprovalNeeded -> {
            FlatInApprovalGlanceAsker.startInApprovalGlanceAsker(to)
            FlatInApprovalGlanceAsker.addVariant(to, FlatInApprovalGlanceAskerVariant.ApprovalNeeded)
            FlatInApprovalGlanceAsker.endInApprovalGlanceAsker(to)
        }
    }

    fun inApprovalPage(from: PageOfApproval): Int {
        val id = text(from.id)
        val state = inApprovalState(from.state)
        val place = inApprovalPlace(from.place)
        val who = from.who?.let { inApprovalWho(it) } ?: 0
        val filedBy = from.filedBy?.let { inApprovalCardText(it) } ?: 0
        val what = from.what?.let { inApprovalWhat(it) } ?: 0
        val end = inApprovalEnd(from.end)
        val silence = inApprovalSilence(from.silence)
        val sections = places(from.sections) { inApprovalChoosing(it) }
        val ticksAllow = from.ticksAllow?.let { inApprovalTicksAllow(it) } ?: 0
        val text = from.text?.let { inApprovalToRead(it) } ?: 0
        val programs = from.programs?.let { inApprovalPrograms(it) } ?: 0
        val options = places(from.options) { inApprovalOffer(it) }
        val folderChoice = from.folderChoice?.let { inApprovalFolderChoice(it) } ?: 0
        val signed = from.signed?.let { inApprovalSigned(it) } ?: 0
        val line = from.line?.let { inApprovalLine(it) } ?: 0
        FlatInApprovalPage.startInApprovalPage(to)
        FlatInApprovalPage.addId(to, id)
        FlatInApprovalPage.addVersion(to, from.version.number)
        FlatInApprovalPage.addChoices(to, from.choices.number)
        FlatInApprovalPage.addState(to, state)
        FlatInApprovalPage.addPlace(to, place)
        FlatInApprovalPage.addWho(to, who)
        FlatInApprovalPage.addFiledBy(to, filedBy)
        FlatInApprovalPage.addWhat(to, what)
        FlatInApprovalPage.addEnd(to, end)
        from.continueUntil?.let { present { FlatInApprovalPage.addContinueUntil(to, it) } }
        FlatInApprovalPage.addSilence(to, silence)
        FlatInApprovalPage.addSections(to, sections)
        FlatInApprovalPage.addTicksAllow(to, ticksAllow)
        FlatInApprovalPage.addText(to, text)
        FlatInApprovalPage.addPrograms(to, programs)
        FlatInApprovalPage.addHasLookalikes(to, from.hasLookalikes)
        FlatInApprovalPage.addOptions(to, options)
        FlatInApprovalPage.addFolderChoice(to, folderChoice)
        from.onlyDecline?.let { present { FlatInApprovalPage.addOnlyDecline(to, it.ordinal) } }
        FlatInApprovalPage.addSigned(to, signed)
        from.keyNote?.let { present { FlatInApprovalPage.addKeyNote(to, it.ordinal) } }
        FlatInApprovalPage.addLine(to, line)
        return FlatInApprovalPage.endInApprovalPage(to)
    }

    fun inApprovalState(from: StateOfApproval): Int = when (from) {
        StateOfApproval.Looking -> {
            FlatInApprovalState.startInApprovalState(to)
            FlatInApprovalState.addVariant(to, FlatInApprovalStateVariant.Looking)
            FlatInApprovalState.endInApprovalState(to)
        }
        StateOfApproval.Away -> {
            FlatInApprovalState.startInApprovalState(to)
            FlatInApprovalState.addVariant(to, FlatInApprovalStateVariant.Away)
            FlatInApprovalState.endInApprovalState(to)
        }
        is StateOfApproval.Open -> {
            FlatInApprovalState.startInApprovalState(to)
            FlatInApprovalState.addVariant(to, FlatInApprovalStateVariant.Open)
            from.without?.let { present { FlatInApprovalState.addWithout(to, it.ordinal) } }
            FlatInApprovalState.endInApprovalState(to)
        }
        is StateOfApproval.Checking -> {
            val option = text(from.option)
            FlatInApprovalState.startInApprovalState(to)
            FlatInApprovalState.addVariant(to, FlatInApprovalStateVariant.Checking)
            FlatInApprovalState.addOption(to, option)
            FlatInApprovalState.endInApprovalState(to)
        }
        is StateOfApproval.Sending -> {
            val option = text(from.option)
            FlatInApprovalState.startInApprovalState(to)
            FlatInApprovalState.addVariant(to, FlatInApprovalStateVariant.Sending)
            FlatInApprovalState.addOption(to, option)
            FlatInApprovalState.endInApprovalState(to)
        }
        is StateOfApproval.Signing -> {
            val length = text(from.length)
            FlatInApprovalState.startInApprovalState(to)
            FlatInApprovalState.addVariant(to, FlatInApprovalStateVariant.Signing)
            FlatInApprovalState.addLength(to, length)
            FlatInApprovalState.endInApprovalState(to)
        }
        StateOfApproval.GivesWay -> {
            FlatInApprovalState.startInApprovalState(to)
            FlatInApprovalState.addVariant(to, FlatInApprovalStateVariant.GivesWay)
            FlatInApprovalState.endInApprovalState(to)
        }
        is StateOfApproval.AtTheVault -> {
            FlatInApprovalState.startInApprovalState(to)
            FlatInApprovalState.addVariant(to, FlatInApprovalStateVariant.AtTheVault)
            FlatInApprovalState.addStep(to, from.step.ordinal)
            FlatInApprovalState.endInApprovalState(to)
        }
        StateOfApproval.Unsure -> {
            FlatInApprovalState.startInApprovalState(to)
            FlatInApprovalState.addVariant(to, FlatInApprovalStateVariant.Unsure)
            FlatInApprovalState.endInApprovalState(to)
        }
        StateOfApproval.NotKnown -> {
            FlatInApprovalState.startInApprovalState(to)
            FlatInApprovalState.addVariant(to, FlatInApprovalStateVariant.NotKnown)
            FlatInApprovalState.endInApprovalState(to)
        }
        StateOfApproval.Over -> {
            FlatInApprovalState.startInApprovalState(to)
            FlatInApprovalState.addVariant(to, FlatInApprovalStateVariant.Over)
            FlatInApprovalState.endInApprovalState(to)
        }
        is StateOfApproval.Settled -> {
            val settled = inApprovalSettled(from.settled)
            FlatInApprovalState.startInApprovalState(to)
            FlatInApprovalState.addVariant(to, FlatInApprovalStateVariant.Settled)
            FlatInApprovalState.addSettled(to, settled)
            FlatInApprovalState.endInApprovalState(to)
        }
        StateOfApproval.Unreadable -> {
            FlatInApprovalState.startInApprovalState(to)
            FlatInApprovalState.addVariant(to, FlatInApprovalStateVariant.Unreadable)
            FlatInApprovalState.endInApprovalState(to)
        }
        is StateOfApproval.Gone -> {
            FlatInApprovalState.startInApprovalState(to)
            FlatInApprovalState.addVariant(to, FlatInApprovalStateVariant.Gone)
            FlatInApprovalState.addGone(to, from.gone.ordinal)
            FlatInApprovalState.endInApprovalState(to)
        }
        StateOfApproval.HasItsOwnPage -> {
            FlatInApprovalState.startInApprovalState(to)
            FlatInApprovalState.addVariant(to, FlatInApprovalStateVariant.HasItsOwnPage)
            FlatInApprovalState.endInApprovalState(to)
        }
    }

    fun inApprovalSettled(from: SettledOfApproval): Int {
        val how = inApprovalEnding(from.how)
        val lasting = places(from.lasting) { all.signed.inSignedPermissionLine(it) }
        val outcome = from.outcome?.let { inApprovalOutcome(it) } ?: 0
        val replacedBy = from.replacedBy?.let { text(it) } ?: 0
        FlatInApprovalSettled.startInApprovalSettled(to)
        FlatInApprovalSettled.addHow(to, how)
        FlatInApprovalSettled.addBy(to, from.by.ordinal)
        from.at?.let { present { FlatInApprovalSettled.addAt(to, it) } }
        FlatInApprovalSettled.addLasting(to, lasting)
        FlatInApprovalSettled.addOutcome(to, outcome)
        FlatInApprovalSettled.addReplacedBy(to, replacedBy)
        return FlatInApprovalSettled.endInApprovalSettled(to)
    }

    fun inApprovalEnding(from: EndingOfApproval): Int = when (from) {
        is EndingOfApproval.Allowed -> {
            val text = from.text?.let { inApprovalCardText(it) } ?: 0
            FlatInApprovalEnding.startInApprovalEnding(to)
            FlatInApprovalEnding.addVariant(to, FlatInApprovalEndingVariant.Allowed)
            FlatInApprovalEnding.addText(to, text)
            FlatInApprovalEnding.endInApprovalEnding(to)
        }
        EndingOfApproval.ApprovalRecorded -> {
            FlatInApprovalEnding.startInApprovalEnding(to)
            FlatInApprovalEnding.addVariant(to, FlatInApprovalEndingVariant.ApprovalRecorded)
            FlatInApprovalEnding.endInApprovalEnding(to)
        }
        is EndingOfApproval.Declined -> {
            val text = from.text?.let { inApprovalCardText(it) } ?: 0
            FlatInApprovalEnding.startInApprovalEnding(to)
            FlatInApprovalEnding.addVariant(to, FlatInApprovalEndingVariant.Declined)
            FlatInApprovalEnding.addText(to, text)
            FlatInApprovalEnding.endInApprovalEnding(to)
        }
        is EndingOfApproval.Unclear -> {
            val text = from.text?.let { inApprovalCardText(it) } ?: 0
            FlatInApprovalEnding.startInApprovalEnding(to)
            FlatInApprovalEnding.addVariant(to, FlatInApprovalEndingVariant.Unclear)
            FlatInApprovalEnding.addText(to, text)
            FlatInApprovalEnding.endInApprovalEnding(to)
        }
        EndingOfApproval.Expired -> {
            FlatInApprovalEnding.startInApprovalEnding(to)
            FlatInApprovalEnding.addVariant(to, FlatInApprovalEndingVariant.Expired)
            FlatInApprovalEnding.endInApprovalEnding(to)
        }
        EndingOfApproval.Withdrawn -> {
            FlatInApprovalEnding.startInApprovalEnding(to)
            FlatInApprovalEnding.addVariant(to, FlatInApprovalEndingVariant.Withdrawn)
            FlatInApprovalEnding.endInApprovalEnding(to)
        }
        EndingOfApproval.AccessAdded -> {
            FlatInApprovalEnding.startInApprovalEnding(to)
            FlatInApprovalEnding.addVariant(to, FlatInApprovalEndingVariant.AccessAdded)
            FlatInApprovalEnding.endInApprovalEnding(to)
        }
        EndingOfApproval.PersonStopped -> {
            FlatInApprovalEnding.startInApprovalEnding(to)
            FlatInApprovalEnding.addVariant(to, FlatInApprovalEndingVariant.PersonStopped)
            FlatInApprovalEnding.endInApprovalEnding(to)
        }
    }

    fun inApprovalOutcome(from: OutcomeOfApproval): Int = when (from) {
        OutcomeOfApproval.Awaited -> {
            FlatInApprovalOutcome.startInApprovalOutcome(to)
            FlatInApprovalOutcome.addVariant(to, FlatInApprovalOutcomeVariant.Awaited)
            FlatInApprovalOutcome.endInApprovalOutcome(to)
        }
        OutcomeOfApproval.Done -> {
            FlatInApprovalOutcome.startInApprovalOutcome(to)
            FlatInApprovalOutcome.addVariant(to, FlatInApprovalOutcomeVariant.Done)
            FlatInApprovalOutcome.endInApprovalOutcome(to)
        }
        is OutcomeOfApproval.NotDone -> {
            val reason = from.reason?.let { text(it) } ?: 0
            FlatInApprovalOutcome.startInApprovalOutcome(to)
            FlatInApprovalOutcome.addVariant(to, FlatInApprovalOutcomeVariant.NotDone)
            FlatInApprovalOutcome.addReason(to, reason)
            FlatInApprovalOutcome.endInApprovalOutcome(to)
        }
        OutcomeOfApproval.NotKnown -> {
            FlatInApprovalOutcome.startInApprovalOutcome(to)
            FlatInApprovalOutcome.addVariant(to, FlatInApprovalOutcomeVariant.NotKnown)
            FlatInApprovalOutcome.endInApprovalOutcome(to)
        }
        is OutcomeOfApproval.Other -> {
            val word = text(from.word)
            FlatInApprovalOutcome.startInApprovalOutcome(to)
            FlatInApprovalOutcome.addVariant(to, FlatInApprovalOutcomeVariant.Other)
            FlatInApprovalOutcome.addWord(to, word)
            FlatInApprovalOutcome.endInApprovalOutcome(to)
        }
    }

    fun inApprovalWhat(from: WhatOfApproval): Int {
        val kind = inApprovalKind(from.kind)
        val media = from.media?.let { inApprovalMedia(it) } ?: 0
        val spending = from.spending?.let { inApprovalSpendingFor(it) } ?: 0
        val title = from.title?.let { inApprovalCardText(it) } ?: 0
        val prompt = from.prompt?.let { inApprovalCardText(it) } ?: 0
        val target = from.target?.let { inApprovalTarget(it) } ?: 0
        val command = from.command?.let { inApprovalCommand(it) } ?: 0
        val tool = from.tool?.let { inApprovalTool(it) } ?: 0
        val note = from.note?.let { inApprovalCardText(it) } ?: 0
        val facts = places(from.facts) { inApprovalFact(it) }
        val explanation = from.explanation?.let { inApprovalLabeled(it) } ?: 0
        val changes = from.changes?.let { inApprovalLabeled(it) } ?: 0
        val warnings = places(from.warnings) { inApprovalCardText(it) }
        val comparison = from.comparison?.let { inApprovalComparison(it) } ?: 0
        val capabilities = places(from.capabilities) { inApprovalFact(it) }
        val preview = from.preview?.let { inApprovalLabeled(it) } ?: 0
        val source = from.source?.let { inApprovalSource(it) } ?: 0
        val dryRun = from.dryRun?.let { inApprovalDryRun(it) } ?: 0
        val field = from.field?.let { inApprovalField(it) } ?: 0
        FlatInApprovalWhat.startInApprovalWhat(to)
        FlatInApprovalWhat.addKind(to, kind)
        FlatInApprovalWhat.addMedia(to, media)
        FlatInApprovalWhat.addSpending(to, spending)
        FlatInApprovalWhat.addTitle(to, title)
        FlatInApprovalWhat.addPrompt(to, prompt)
        FlatInApprovalWhat.addTarget(to, target)
        FlatInApprovalWhat.addCommand(to, command)
        FlatInApprovalWhat.addTool(to, tool)
        FlatInApprovalWhat.addNote(to, note)
        FlatInApprovalWhat.addFacts(to, facts)
        FlatInApprovalWhat.addExplanation(to, explanation)
        FlatInApprovalWhat.addChanges(to, changes)
        FlatInApprovalWhat.addWarnings(to, warnings)
        FlatInApprovalWhat.addComparison(to, comparison)
        FlatInApprovalWhat.addCapabilities(to, capabilities)
        FlatInApprovalWhat.addPreview(to, preview)
        FlatInApprovalWhat.addSource(to, source)
        FlatInApprovalWhat.addDryRun(to, dryRun)
        FlatInApprovalWhat.addField(to, field)
        FlatInApprovalWhat.addHasSignIn(to, from.hasSignIn)
        return FlatInApprovalWhat.endInApprovalWhat(to)
    }

    fun inApprovalKind(from: KindOfApproval): Int = when (from) {
        KindOfApproval.Consent -> {
            FlatInApprovalKind.startInApprovalKind(to)
            FlatInApprovalKind.addVariant(to, FlatInApprovalKindVariant.Consent)
            FlatInApprovalKind.endInApprovalKind(to)
        }
        KindOfApproval.ToolPermission -> {
            FlatInApprovalKind.startInApprovalKind(to)
            FlatInApprovalKind.addVariant(to, FlatInApprovalKindVariant.ToolPermission)
            FlatInApprovalKind.endInApprovalKind(to)
        }
        KindOfApproval.MacosPermission -> {
            FlatInApprovalKind.startInApprovalKind(to)
            FlatInApprovalKind.addVariant(to, FlatInApprovalKindVariant.MacosPermission)
            FlatInApprovalKind.endInApprovalKind(to)
        }
        KindOfApproval.SandboxEscape -> {
            FlatInApprovalKind.startInApprovalKind(to)
            FlatInApprovalKind.addVariant(to, FlatInApprovalKindVariant.SandboxEscape)
            FlatInApprovalKind.endInApprovalKind(to)
        }
        KindOfApproval.Install -> {
            FlatInApprovalKind.startInApprovalKind(to)
            FlatInApprovalKind.addVariant(to, FlatInApprovalKindVariant.Install)
            FlatInApprovalKind.endInApprovalKind(to)
        }
        KindOfApproval.FlowDecision -> {
            FlatInApprovalKind.startInApprovalKind(to)
            FlatInApprovalKind.addVariant(to, FlatInApprovalKindVariant.FlowDecision)
            FlatInApprovalKind.endInApprovalKind(to)
        }
        KindOfApproval.Permission -> {
            FlatInApprovalKind.startInApprovalKind(to)
            FlatInApprovalKind.addVariant(to, FlatInApprovalKindVariant.Permission)
            FlatInApprovalKind.endInApprovalKind(to)
        }
        KindOfApproval.Settings -> {
            FlatInApprovalKind.startInApprovalKind(to)
            FlatInApprovalKind.addVariant(to, FlatInApprovalKindVariant.Settings)
            FlatInApprovalKind.endInApprovalKind(to)
        }
        KindOfApproval.SecretUse -> {
            FlatInApprovalKind.startInApprovalKind(to)
            FlatInApprovalKind.addVariant(to, FlatInApprovalKindVariant.SecretUse)
            FlatInApprovalKind.endInApprovalKind(to)
        }
        KindOfApproval.VaultAccess -> {
            FlatInApprovalKind.startInApprovalKind(to)
            FlatInApprovalKind.addVariant(to, FlatInApprovalKindVariant.VaultAccess)
            FlatInApprovalKind.endInApprovalKind(to)
        }
        KindOfApproval.RecoveryTransfer -> {
            FlatInApprovalKind.startInApprovalKind(to)
            FlatInApprovalKind.addVariant(to, FlatInApprovalKindVariant.RecoveryTransfer)
            FlatInApprovalKind.endInApprovalKind(to)
        }
        KindOfApproval.RecoveryFile -> {
            FlatInApprovalKind.startInApprovalKind(to)
            FlatInApprovalKind.addVariant(to, FlatInApprovalKindVariant.RecoveryFile)
            FlatInApprovalKind.endInApprovalKind(to)
        }
        is KindOfApproval.Other -> {
            val word = text(from.word)
            FlatInApprovalKind.startInApprovalKind(to)
            FlatInApprovalKind.addVariant(to, FlatInApprovalKindVariant.Other)
            FlatInApprovalKind.addWord(to, word)
            FlatInApprovalKind.endInApprovalKind(to)
        }
    }

    fun inApprovalMedia(from: MediaOfApproval): Int {
        val agentId = text(from.agentId)
        val projectId = from.projectId?.let { text(it) } ?: 0
        val workspaceId = from.workspaceId?.let { text(it) } ?: 0
        val requestId = from.requestId?.let { text(it) } ?: 0
        val output = inApprovalCardText(from.output)
        val provider = inApprovalCardText(from.provider)
        val model = inApprovalCardText(from.model)
        val rule = from.rule?.let { inApprovalMediaRule(it) } ?: 0
        val allowances = places(from.allowances) { inApprovalMediaRule(it) }
        val limits = places(from.limits) { inApprovalMediaLimit(it) }
        FlatInApprovalMedia.startInApprovalMedia(to)
        FlatInApprovalMedia.addAgentId(to, agentId)
        FlatInApprovalMedia.addProjectId(to, projectId)
        FlatInApprovalMedia.addWorkspaceId(to, workspaceId)
        FlatInApprovalMedia.addRequestId(to, requestId)
        FlatInApprovalMedia.addKind(to, from.kind.ordinal)
        FlatInApprovalMedia.addOutput(to, output)
        FlatInApprovalMedia.addProvider(to, provider)
        FlatInApprovalMedia.addModel(to, model)
        FlatInApprovalMedia.addEstimateNanos(to, from.estimateNanos)
        from.maximumNanos?.let { present { FlatInApprovalMedia.addMaximumNanos(to, it) } }
        FlatInApprovalMedia.addReason(to, from.reason.ordinal)
        FlatInApprovalMedia.addRule(to, rule)
        FlatInApprovalMedia.addAllowances(to, allowances)
        FlatInApprovalMedia.addLimits(to, limits)
        return FlatInApprovalMedia.endInApprovalMedia(to)
    }

    fun inApprovalMediaRule(from: MediaRuleOfApproval): Int {
        val ruleId = text(from.ruleId)
        val scope = text(from.scope)
        val id = from.id?.let { text(it) } ?: 0
        val covers = text(from.covers)
        val mode = text(from.mode)
        val period = from.period?.let { text(it) } ?: 0
        FlatInApprovalMediaRule.startInApprovalMediaRule(to)
        FlatInApprovalMediaRule.addRuleId(to, ruleId)
        FlatInApprovalMediaRule.addScope(to, scope)
        FlatInApprovalMediaRule.addId(to, id)
        FlatInApprovalMediaRule.addCovers(to, covers)
        FlatInApprovalMediaRule.addMode(to, mode)
        FlatInApprovalMediaRule.addPeriod(to, period)
        from.limitNanos?.let { present { FlatInApprovalMediaRule.addLimitNanos(to, it) } }
        from.spentNanos?.let { present { FlatInApprovalMediaRule.addSpentNanos(to, it) } }
        from.remainingNanos?.let { present { FlatInApprovalMediaRule.addRemainingNanos(to, it) } }
        return FlatInApprovalMediaRule.endInApprovalMediaRule(to)
    }

    fun inApprovalMediaLimit(from: MediaLimitOfApproval): Int {
        val scope = text(from.scope)
        val id = from.id?.let { text(it) } ?: 0
        val period = text(from.period)
        val extensions = from.extensions?.let { text(it) } ?: 0
        FlatInApprovalMediaLimit.startInApprovalMediaLimit(to)
        FlatInApprovalMediaLimit.addScope(to, scope)
        FlatInApprovalMediaLimit.addId(to, id)
        FlatInApprovalMediaLimit.addPeriod(to, period)
        FlatInApprovalMediaLimit.addLimitNanos(to, from.limitNanos)
        from.spentNanos?.let { present { FlatInApprovalMediaLimit.addSpentNanos(to, it) } }
        FlatInApprovalMediaLimit.addRemainingNanos(to, from.remainingNanos)
        from.resetsAtMs?.let { present { FlatInApprovalMediaLimit.addResetsAtMs(to, it) } }
        FlatInApprovalMediaLimit.addExtensions(to, extensions)
        return FlatInApprovalMediaLimit.endInApprovalMediaLimit(to)
    }

    fun inApprovalSpendingFor(from: SpendingForOfApproval): Int {
        val agentId = from.agentId?.let { text(it) } ?: 0
        val projectId = from.projectId?.let { text(it) } ?: 0
        val credentialId = from.credentialId?.let { text(it) } ?: 0
        FlatInApprovalSpendingFor.startInApprovalSpendingFor(to)
        FlatInApprovalSpendingFor.addAgentId(to, agentId)
        FlatInApprovalSpendingFor.addProjectId(to, projectId)
        FlatInApprovalSpendingFor.addCredentialId(to, credentialId)
        return FlatInApprovalSpendingFor.endInApprovalSpendingFor(to)
    }

    fun inApprovalTarget(from: TargetOfApproval): Int {
        val kind = text(from.kind)
        val label = inApprovalCardText(from.label)
        val id = from.id?.let { text(it) } ?: 0
        FlatInApprovalTarget.startInApprovalTarget(to)
        FlatInApprovalTarget.addKind(to, kind)
        FlatInApprovalTarget.addLabel(to, label)
        FlatInApprovalTarget.addId(to, id)
        FlatInApprovalTarget.addIsNamed(to, from.isNamed)
        return FlatInApprovalTarget.endInApprovalTarget(to)
    }

    fun inApprovalCommand(from: CommandOfApproval): Int {
        val text = inApprovalCardText(from.text)
        val folder = inApprovalCardText(from.folder)
        val shell = inApprovalCardText(from.shell)
        val marked = inApprovalCommandParts(from.marked)
        val level = text(from.level)
        val reason = inApprovalCardText(from.reason)
        val note = from.note?.let { inApprovalCardText(it) } ?: 0
        FlatInApprovalCommand.startInApprovalCommand(to)
        FlatInApprovalCommand.addText(to, text)
        FlatInApprovalCommand.addFolder(to, folder)
        FlatInApprovalCommand.addShell(to, shell)
        FlatInApprovalCommand.addMarked(to, marked)
        FlatInApprovalCommand.addLevel(to, level)
        FlatInApprovalCommand.addKeepsRunning(to, from.keepsRunning)
        FlatInApprovalCommand.addReason(to, reason)
        FlatInApprovalCommand.addNote(to, note)
        return FlatInApprovalCommand.endInApprovalCommand(to)
    }

    fun inApprovalCommandParts(from: CommandPartsOfApproval): Int {
        val lines = places(from.lines) { inApprovalParagraph(it) }
        val folder = inApprovalParagraph(from.folder)
        val shell = inApprovalParagraph(from.shell)
        FlatInApprovalCommandParts.startInApprovalCommandParts(to)
        FlatInApprovalCommandParts.addLines(to, lines)
        FlatInApprovalCommandParts.addFolder(to, folder)
        FlatInApprovalCommandParts.addShell(to, shell)
        return FlatInApprovalCommandParts.endInApprovalCommandParts(to)
    }

    fun inApprovalParagraph(from: ParagraphOfApproval): Int {
        val parts = places(from.parts) { inApprovalPart(it) }
        FlatInApprovalParagraph.startInApprovalParagraph(to)
        FlatInApprovalParagraph.addParts(to, parts)
        return FlatInApprovalParagraph.endInApprovalParagraph(to)
    }

    fun inApprovalPart(from: PartOfApproval): Int = when (from) {
        is PartOfApproval.Words -> {
            val text = text(from.text)
            FlatInApprovalPart.startInApprovalPart(to)
            FlatInApprovalPart.addVariant(to, FlatInApprovalPartVariant.Words)
            FlatInApprovalPart.addText(to, text)
            FlatInApprovalPart.endInApprovalPart(to)
        }
        is PartOfApproval.Code -> {
            val text = text(from.text)
            FlatInApprovalPart.startInApprovalPart(to)
            FlatInApprovalPart.addVariant(to, FlatInApprovalPartVariant.Code)
            FlatInApprovalPart.addText(to, text)
            FlatInApprovalPart.endInApprovalPart(to)
        }
        is PartOfApproval.Lookalike -> {
            val text = text(from.text)
            FlatInApprovalPart.startInApprovalPart(to)
            FlatInApprovalPart.addVariant(to, FlatInApprovalPartVariant.Lookalike)
            FlatInApprovalPart.addText(to, text)
            FlatInApprovalPart.endInApprovalPart(to)
        }
    }

    fun inApprovalTool(from: ToolOfApproval): Int {
        val command = from.command?.let { inApprovalCardText(it) } ?: 0
        val paths = places(from.paths) { inApprovalCardText(it) }
        val covers = from.covers?.let { inApprovalCardText(it) } ?: 0
        val operation = from.operation?.let { text(it) } ?: 0
        val home = from.home?.let { text(it) } ?: 0
        val suggestedIs = from.suggestedIs?.let { text(it) } ?: 0
        FlatInApprovalTool.startInApprovalTool(to)
        FlatInApprovalTool.addCommand(to, command)
        FlatInApprovalTool.addPaths(to, paths)
        FlatInApprovalTool.addCovers(to, covers)
        FlatInApprovalTool.addOperation(to, operation)
        FlatInApprovalTool.addHome(to, home)
        FlatInApprovalTool.addSuggestedIs(to, suggestedIs)
        FlatInApprovalTool.addHasLastingYes(to, from.hasLastingYes)
        return FlatInApprovalTool.endInApprovalTool(to)
    }

    fun inApprovalFact(from: FactOfApproval): Int {
        val label = inApprovalCardText(from.label)
        val value = inApprovalCardText(from.value)
        FlatInApprovalFact.startInApprovalFact(to)
        FlatInApprovalFact.addLabel(to, label)
        FlatInApprovalFact.addValue(to, value)
        return FlatInApprovalFact.endInApprovalFact(to)
    }

    fun inApprovalLabeled(from: LabeledOfApproval): Int {
        val label = inApprovalCardText(from.label)
        val text = inApprovalCardText(from.text)
        FlatInApprovalLabeled.startInApprovalLabeled(to)
        FlatInApprovalLabeled.addLabel(to, label)
        FlatInApprovalLabeled.addText(to, text)
        return FlatInApprovalLabeled.endInApprovalLabeled(to)
    }

    fun inApprovalComparison(from: ComparisonOfApproval): Int {
        val against = inApprovalCardText(from.against)
        val note = from.note?.let { inApprovalCardText(it) } ?: 0
        val rows = places(from.rows) { inApprovalDifference(it) }
        FlatInApprovalComparison.startInApprovalComparison(to)
        FlatInApprovalComparison.addAgainst(to, against)
        FlatInApprovalComparison.addNote(to, note)
        FlatInApprovalComparison.addRows(to, rows)
        return FlatInApprovalComparison.endInApprovalComparison(to)
    }

    fun inApprovalDifference(from: DifferenceOfApproval): Int {
        val label = inApprovalCardText(from.label)
        val change = inApprovalChange(from.change)
        FlatInApprovalDifference.startInApprovalDifference(to)
        FlatInApprovalDifference.addLabel(to, label)
        FlatInApprovalDifference.addChange(to, change)
        return FlatInApprovalDifference.endInApprovalDifference(to)
    }

    fun inApprovalChange(from: ChangeOfApproval): Int = when (from) {
        is ChangeOfApproval.Changed -> {
            val before = from.before?.let { inApprovalCardText(it) } ?: 0
            val after = inApprovalCardText(from.after)
            FlatInApprovalChange.startInApprovalChange(to)
            FlatInApprovalChange.addVariant(to, FlatInApprovalChangeVariant.Changed)
            FlatInApprovalChange.addBefore(to, before)
            FlatInApprovalChange.addAfter(to, after)
            FlatInApprovalChange.endInApprovalChange(to)
        }
        is ChangeOfApproval.Added -> {
            val text = inApprovalCardText(from.text)
            FlatInApprovalChange.startInApprovalChange(to)
            FlatInApprovalChange.addVariant(to, FlatInApprovalChangeVariant.Added)
            FlatInApprovalChange.addText(to, text)
            FlatInApprovalChange.endInApprovalChange(to)
        }
        is ChangeOfApproval.Removed -> {
            val text = inApprovalCardText(from.text)
            FlatInApprovalChange.startInApprovalChange(to)
            FlatInApprovalChange.addVariant(to, FlatInApprovalChangeVariant.Removed)
            FlatInApprovalChange.addText(to, text)
            FlatInApprovalChange.endInApprovalChange(to)
        }
        is ChangeOfApproval.Other -> {
            val list = places(from.list) { inApprovalCardText(it) }
            FlatInApprovalChange.startInApprovalChange(to)
            FlatInApprovalChange.addVariant(to, FlatInApprovalChangeVariant.Other)
            FlatInApprovalChange.addList(to, list)
            FlatInApprovalChange.endInApprovalChange(to)
        }
    }

    fun inApprovalSource(from: SourceOfApproval): Int {
        val language = text(from.language)
        val text = inApprovalCardText(from.text)
        FlatInApprovalSource.startInApprovalSource(to)
        FlatInApprovalSource.addLanguage(to, language)
        FlatInApprovalSource.addText(to, text)
        return FlatInApprovalSource.endInApprovalSource(to)
    }

    fun inApprovalDryRun(from: DryRunOfApproval): Int {
        val summary = inApprovalCardText(from.summary)
        val would = places(from.would) { inApprovalCardText(it) }
        val problems = places(from.problems) { inApprovalCardText(it) }
        FlatInApprovalDryRun.startInApprovalDryRun(to)
        FlatInApprovalDryRun.addSummary(to, summary)
        FlatInApprovalDryRun.addWould(to, would)
        FlatInApprovalDryRun.addProblems(to, problems)
        return FlatInApprovalDryRun.endInApprovalDryRun(to)
    }

    fun inApprovalField(from: FieldOfApproval): Int {
        val label = inApprovalCardText(from.label)
        val requester = from.requester?.let { inApprovalCardText(it) } ?: 0
        FlatInApprovalField.startInApprovalField(to)
        FlatInApprovalField.addVersion(to, from.version.number)
        FlatInApprovalField.addLabel(to, label)
        FlatInApprovalField.addRequester(to, requester)
        FlatInApprovalField.addMaxBytes(to, from.maxBytes)
        FlatInApprovalField.addState(to, from.state.ordinal)
        FlatInApprovalField.addCleared(to, from.cleared)
        return FlatInApprovalField.endInApprovalField(to)
    }

    fun inApprovalEnd(from: EndOfApproval): Int = when (from) {
        EndOfApproval.Never -> {
            FlatInApprovalEnd.startInApprovalEnd(to)
            FlatInApprovalEnd.addVariant(to, FlatInApprovalEndVariant.Never)
            FlatInApprovalEnd.endInApprovalEnd(to)
        }
        is EndOfApproval.At -> {
            FlatInApprovalEnd.startInApprovalEnd(to)
            FlatInApprovalEnd.addVariant(to, FlatInApprovalEndVariant.At)
            FlatInApprovalEnd.addAt(to, from.at)
            FlatInApprovalEnd.endInApprovalEnd(to)
        }
        EndOfApproval.NotKnown -> {
            FlatInApprovalEnd.startInApprovalEnd(to)
            FlatInApprovalEnd.addVariant(to, FlatInApprovalEndVariant.NotKnown)
            FlatInApprovalEnd.endInApprovalEnd(to)
        }
    }

    fun inApprovalSilence(from: SilenceOfApproval): Int = when (from) {
        is SilenceOfApproval.Words -> {
            val text = inApprovalCardText(from.text)
            FlatInApprovalSilence.startInApprovalSilence(to)
            FlatInApprovalSilence.addVariant(to, FlatInApprovalSilenceVariant.Words)
            FlatInApprovalSilence.addText(to, text)
            FlatInApprovalSilence.endInApprovalSilence(to)
        }
        is SilenceOfApproval.Option -> {
            val text = inApprovalCardText(from.text)
            FlatInApprovalSilence.startInApprovalSilence(to)
            FlatInApprovalSilence.addVariant(to, FlatInApprovalSilenceVariant.Option)
            FlatInApprovalSilence.addText(to, text)
            FlatInApprovalSilence.endInApprovalSilence(to)
        }
        SilenceOfApproval.NotSaid -> {
            FlatInApprovalSilence.startInApprovalSilence(to)
            FlatInApprovalSilence.addVariant(to, FlatInApprovalSilenceVariant.NotSaid)
            FlatInApprovalSilence.endInApprovalSilence(to)
        }
    }

    fun inApprovalChoosing(from: ChoosingOfApproval): Int {
        val section = inApprovalSection(from.section)
        val chosen = places(from.chosen) { text(it) }
        val rows = places(from.rows) { inApprovalTicked(it) }
        FlatInApprovalChoosing.startInApprovalChoosing(to)
        FlatInApprovalChoosing.addSection(to, section)
        FlatInApprovalChoosing.addChosen(to, chosen)
        FlatInApprovalChoosing.addRows(to, rows)
        FlatInApprovalChoosing.addFits(to, from.fits)
        return FlatInApprovalChoosing.endInApprovalChoosing(to)
    }

    fun inApprovalSection(from: SectionOfApproval): Int {
        val key = text(from.key)
        val label = inApprovalCardText(from.label)
        val itemNoun = from.itemNoun?.let { text(it) } ?: 0
        val options = places(from.options) { inApprovalThing(it) }
        FlatInApprovalSection.startInApprovalSection(to)
        FlatInApprovalSection.addKey(to, key)
        FlatInApprovalSection.addLabel(to, label)
        FlatInApprovalSection.addItemNoun(to, itemNoun)
        FlatInApprovalSection.addMin(to, from.min)
        FlatInApprovalSection.addMax(to, from.max)
        FlatInApprovalSection.addOptions(to, options)
        FlatInApprovalSection.addSignsGrants(to, from.signsGrants)
        return FlatInApprovalSection.endInApprovalSection(to)
    }

    fun inApprovalThing(from: ThingOfApproval): Int {
        val id = text(from.id)
        val label = inApprovalCardText(from.label)
        val title = inApprovalCardText(from.title)
        val detail = from.detail?.let { inApprovalCardText(it) } ?: 0
        val within = from.within?.let { text(it) } ?: 0
        FlatInApprovalThing.startInApprovalThing(to)
        FlatInApprovalThing.addId(to, id)
        FlatInApprovalThing.addLabel(to, label)
        FlatInApprovalThing.addTitle(to, title)
        FlatInApprovalThing.addDetail(to, detail)
        FlatInApprovalThing.addWithin(to, within)
        FlatInApprovalThing.addStaysOut(to, from.staysOut)
        from.more?.let { present { FlatInApprovalThing.addMore(to, it) } }
        return FlatInApprovalThing.endInApprovalThing(to)
    }

    fun inApprovalTicked(from: TickedOfApproval): Int {
        FlatInApprovalTicked.startInApprovalTicked(to)
        FlatInApprovalTicked.addMark(to, from.mark.ordinal)
        FlatInApprovalTicked.addCanChange(to, from.canChange)
        FlatInApprovalTicked.addNoLongerFollows(to, from.noLongerFollows)
        return FlatInApprovalTicked.endInApprovalTicked(to)
    }

    fun inApprovalTicksAllow(from: TicksAllowOfApproval): Int = when (from) {
        TicksAllowOfApproval.Reading -> {
            FlatInApprovalTicksAllow.startInApprovalTicksAllow(to)
            FlatInApprovalTicksAllow.addVariant(to, FlatInApprovalTicksAllowVariant.Reading)
            FlatInApprovalTicksAllow.endInApprovalTicksAllow(to)
        }
        is TicksAllowOfApproval.These -> {
            val permissions = places(from.permissions) { inApprovalForGood(it) }
            FlatInApprovalTicksAllow.startInApprovalTicksAllow(to)
            FlatInApprovalTicksAllow.addVariant(to, FlatInApprovalTicksAllowVariant.These)
            FlatInApprovalTicksAllow.addPermissions(to, permissions)
            FlatInApprovalTicksAllow.endInApprovalTicksAllow(to)
        }
        TicksAllowOfApproval.NotRead -> {
            FlatInApprovalTicksAllow.startInApprovalTicksAllow(to)
            FlatInApprovalTicksAllow.addVariant(to, FlatInApprovalTicksAllowVariant.NotRead)
            FlatInApprovalTicksAllow.endInApprovalTicksAllow(to)
        }
        is TicksAllowOfApproval.CannotBeSigned -> {
            val why = all.signed.inSignedOnlyNo(from.why)
            FlatInApprovalTicksAllow.startInApprovalTicksAllow(to)
            FlatInApprovalTicksAllow.addVariant(to, FlatInApprovalTicksAllowVariant.CannotBeSigned)
            FlatInApprovalTicksAllow.addWhy(to, why)
            FlatInApprovalTicksAllow.endInApprovalTicksAllow(to)
        }
    }

    fun inApprovalForGood(from: ForGoodOfApproval): Int {
        val section = from.section?.let { text(it) } ?: 0
        val lines = places(from.lines) { all.signed.inSignedPermissionLine(it) }
        val permission = all.signed.inSignedPermission(from.permission)
        val lasts = all.signed.inSignedLasts(from.lasts)
        FlatInApprovalForGood.startInApprovalForGood(to)
        FlatInApprovalForGood.addSection(to, section)
        FlatInApprovalForGood.addLines(to, lines)
        FlatInApprovalForGood.addPermission(to, permission)
        FlatInApprovalForGood.addLasts(to, lasts)
        return FlatInApprovalForGood.endInApprovalForGood(to)
    }

    fun inApprovalToRead(from: ToReadOfApproval): Int {
        val label = inApprovalCardText(from.label)
        val isIt = inApprovalTextIs(from.`is`)
        FlatInApprovalToRead.startInApprovalToRead(to)
        FlatInApprovalToRead.addLabel(to, label)
        FlatInApprovalToRead.addIsIt(to, isIt)
        return FlatInApprovalToRead.endInApprovalToRead(to)
    }

    fun inApprovalTextIs(from: TextIsOfApproval): Int = when (from) {
        TextIsOfApproval.Opening -> {
            FlatInApprovalTextIs.startInApprovalTextIs(to)
            FlatInApprovalTextIs.addVariant(to, FlatInApprovalTextIsVariant.Opening)
            FlatInApprovalTextIs.endInApprovalTextIs(to)
        }
        is TextIsOfApproval.Here -> {
            FlatInApprovalTextIs.startInApprovalTextIs(to)
            FlatInApprovalTextIs.addVariant(to, FlatInApprovalTextIsVariant.Here)
            FlatInApprovalTextIs.addText(to, from.text.number)
            FlatInApprovalTextIs.addWasRead(to, from.wasRead)
            FlatInApprovalTextIs.endInApprovalTextIs(to)
        }
        TextIsOfApproval.Failed -> {
            FlatInApprovalTextIs.startInApprovalTextIs(to)
            FlatInApprovalTextIs.addVariant(to, FlatInApprovalTextIsVariant.Failed)
            FlatInApprovalTextIs.endInApprovalTextIs(to)
        }
        TextIsOfApproval.NotOnThisPhone -> {
            FlatInApprovalTextIs.startInApprovalTextIs(to)
            FlatInApprovalTextIs.addVariant(to, FlatInApprovalTextIsVariant.NotOnThisPhone)
            FlatInApprovalTextIs.endInApprovalTextIs(to)
        }
    }

    fun inApprovalPrograms(from: ProgramsOfApproval): Int {
        val project = inApprovalCardText(from.project)
        val markedProject = inApprovalParagraph(from.markedProject)
        val programs = places(from.programs) { inApprovalCardText(it) }
        val markedPrograms = places(from.markedPrograms) { inApprovalParagraph(it) }
        val worktrees = from.worktrees?.let { inApprovalWorktrees(it) } ?: 0
        FlatInApprovalPrograms.startInApprovalPrograms(to)
        FlatInApprovalPrograms.addProject(to, project)
        FlatInApprovalPrograms.addMarkedProject(to, markedProject)
        FlatInApprovalPrograms.addPrograms(to, programs)
        FlatInApprovalPrograms.addMarkedPrograms(to, markedPrograms)
        FlatInApprovalPrograms.addWorktrees(to, worktrees)
        FlatInApprovalPrograms.addAre(to, from.are.ordinal)
        return FlatInApprovalPrograms.endInApprovalPrograms(to)
    }

    fun inApprovalWorktrees(from: WorktreesOfApproval): Int {
        val folders = places(from.folders) { inApprovalCardText(it) }
        val markedFolders = places(from.markedFolders) { inApprovalParagraph(it) }
        FlatInApprovalWorktrees.startInApprovalWorktrees(to)
        FlatInApprovalWorktrees.addFolders(to, folders)
        FlatInApprovalWorktrees.addMarkedFolders(to, markedFolders)
        FlatInApprovalWorktrees.addIsTicked(to, from.isTicked)
        return FlatInApprovalWorktrees.endInApprovalWorktrees(to)
    }

    fun inApprovalOffer(from: OfferOfApproval): Int {
        val id = text(from.id)
        val label = inApprovalCardText(from.label)
        val detail = from.detail?.let { inApprovalCardText(it) } ?: 0
        val signs = from.signs?.let { inApprovalSigns(it) } ?: 0
        val pale = from.pale?.let { inApprovalPale(it) } ?: 0
        FlatInApprovalOffer.startInApprovalOffer(to)
        FlatInApprovalOffer.addId(to, id)
        FlatInApprovalOffer.addLabel(to, label)
        FlatInApprovalOffer.addDetail(to, detail)
        FlatInApprovalOffer.addAllows(to, from.allows)
        FlatInApprovalOffer.addIsDangerous(to, from.isDangerous)
        FlatInApprovalOffer.addTakesTwoTaps(to, from.takesTwoTaps)
        FlatInApprovalOffer.addIsArmed(to, from.isArmed)
        FlatInApprovalOffer.addNeedsCheck(to, from.needsCheck)
        FlatInApprovalOffer.addThenATapIsEnough(to, from.thenATapIsEnough)
        FlatInApprovalOffer.addSigns(to, signs)
        FlatInApprovalOffer.addPale(to, pale)
        FlatInApprovalOffer.addIsReady(to, from.isReady)
        FlatInApprovalOffer.addWaitsForTheEnd(to, from.waitsForTheEnd)
        return FlatInApprovalOffer.endInApprovalOffer(to)
    }

    fun inApprovalSigns(from: SignsOfApproval): Int {
        val choice = from.choice?.let { inApprovalForGood(it) } ?: 0
        val rows = from.rows?.let { inApprovalRows(it) } ?: 0
        FlatInApprovalSigns.startInApprovalSigns(to)
        FlatInApprovalSigns.addChoice(to, choice)
        FlatInApprovalSigns.addRows(to, rows)
        return FlatInApprovalSigns.endInApprovalSigns(to)
    }

    fun inApprovalRows(from: RowsOfApproval): Int {
        FlatInApprovalRows.startInApprovalRows(to)
        FlatInApprovalRows.addId(to, from.id.number)
        FlatInApprovalRows.addOnASheet(to, from.onASheet)
        FlatInApprovalRows.addWasRead(to, from.wasRead)
        return FlatInApprovalRows.endInApprovalRows(to)
    }

    fun inApprovalPale(from: PaleOfApproval): Int = when (from) {
        is PaleOfApproval.CannotBeSigned -> {
            val why = all.signed.inSignedOnlyNo(from.why)
            FlatInApprovalPale.startInApprovalPale(to)
            FlatInApprovalPale.addVariant(to, FlatInApprovalPaleVariant.CannotBeSigned)
            FlatInApprovalPale.addWhy(to, why)
            FlatInApprovalPale.endInApprovalPale(to)
        }
        PaleOfApproval.ComputerTooOld -> {
            FlatInApprovalPale.startInApprovalPale(to)
            FlatInApprovalPale.addVariant(to, FlatInApprovalPaleVariant.ComputerTooOld)
            FlatInApprovalPale.endInApprovalPale(to)
        }
        PaleOfApproval.NotReadYet -> {
            FlatInApprovalPale.startInApprovalPale(to)
            FlatInApprovalPale.addVariant(to, FlatInApprovalPaleVariant.NotReadYet)
            FlatInApprovalPale.endInApprovalPale(to)
        }
        is PaleOfApproval.NotHere -> {
            val notHereWhy = inApprovalNotHere(from.why)
            FlatInApprovalPale.startInApprovalPale(to)
            FlatInApprovalPale.addVariant(to, FlatInApprovalPaleVariant.NotHere)
            FlatInApprovalPale.addNotHereWhy(to, notHereWhy)
            FlatInApprovalPale.endInApprovalPale(to)
        }
    }

    fun inApprovalNotHere(from: NotHereOfApproval): Int = when (from) {
        NotHereOfApproval.Preparing -> {
            FlatInApprovalNotHere.startInApprovalNotHere(to)
            FlatInApprovalNotHere.addVariant(to, FlatInApprovalNotHereVariant.Preparing)
            FlatInApprovalNotHere.endInApprovalNotHere(to)
        }
        NotHereOfApproval.NoScreenLock -> {
            FlatInApprovalNotHere.startInApprovalNotHere(to)
            FlatInApprovalNotHere.addVariant(to, FlatInApprovalNotHereVariant.NoScreenLock)
            FlatInApprovalNotHere.endInApprovalNotHere(to)
        }
        NotHereOfApproval.NoFinger -> {
            FlatInApprovalNotHere.startInApprovalNotHere(to)
            FlatInApprovalNotHere.addVariant(to, FlatInApprovalNotHereVariant.NoFinger)
            FlatInApprovalNotHere.endInApprovalNotHere(to)
        }
        NotHereOfApproval.NoSensor -> {
            FlatInApprovalNotHere.startInApprovalNotHere(to)
            FlatInApprovalNotHere.addVariant(to, FlatInApprovalNotHereVariant.NoSensor)
            FlatInApprovalNotHere.endInApprovalNotHere(to)
        }
        NotHereOfApproval.NotAccepted -> {
            FlatInApprovalNotHere.startInApprovalNotHere(to)
            FlatInApprovalNotHere.addVariant(to, FlatInApprovalNotHereVariant.NotAccepted)
            FlatInApprovalNotHere.endInApprovalNotHere(to)
        }
        NotHereOfApproval.NotAcceptedAtTheVault -> {
            FlatInApprovalNotHere.startInApprovalNotHere(to)
            FlatInApprovalNotHere.addVariant(to, FlatInApprovalNotHereVariant.NotAcceptedAtTheVault)
            FlatInApprovalNotHere.endInApprovalNotHere(to)
        }
        NotHereOfApproval.VaultTakesNoPhones -> {
            FlatInApprovalNotHere.startInApprovalNotHere(to)
            FlatInApprovalNotHere.addVariant(to, FlatInApprovalNotHereVariant.VaultTakesNoPhones)
            FlatInApprovalNotHere.endInApprovalNotHere(to)
        }
        NotHereOfApproval.VaultRefusesThisPhone -> {
            FlatInApprovalNotHere.startInApprovalNotHere(to)
            FlatInApprovalNotHere.addVariant(to, FlatInApprovalNotHereVariant.VaultRefusesThisPhone)
            FlatInApprovalNotHere.endInApprovalNotHere(to)
        }
        is NotHereOfApproval.VaultWantsAWord -> {
            val phone = text(from.phone)
            FlatInApprovalNotHere.startInApprovalNotHere(to)
            FlatInApprovalNotHere.addVariant(to, FlatInApprovalNotHereVariant.VaultWantsAWord)
            FlatInApprovalNotHere.addPhone(to, phone)
            FlatInApprovalNotHere.endInApprovalNotHere(to)
        }
        NotHereOfApproval.VaultIsElsewhere -> {
            FlatInApprovalNotHere.startInApprovalNotHere(to)
            FlatInApprovalNotHere.addVariant(to, FlatInApprovalNotHereVariant.VaultIsElsewhere)
            FlatInApprovalNotHere.endInApprovalNotHere(to)
        }
        NotHereOfApproval.VaultIsAway -> {
            FlatInApprovalNotHere.startInApprovalNotHere(to)
            FlatInApprovalNotHere.addVariant(to, FlatInApprovalNotHereVariant.VaultIsAway)
            FlatInApprovalNotHere.endInApprovalNotHere(to)
        }
    }

    fun inApprovalFolderChoice(from: FolderChoiceOfApproval): Int {
        val chosen = all.cardwords.inCardwordsChoice(from.chosen)
        val offered = places(from.offered) { all.cardwords.inCardwordsChoice(it) }
        FlatInApprovalFolderChoice.startInApprovalFolderChoice(to)
        FlatInApprovalFolderChoice.addChosen(to, chosen)
        FlatInApprovalFolderChoice.addOffered(to, offered)
        return FlatInApprovalFolderChoice.endInApprovalFolderChoice(to)
    }

    fun inApprovalSigned(from: SignedOfApproval): Int {
        val facts = from.facts?.let { all.signed.inSignedFacts(it) } ?: 0
        val onlyNo = places(from.onlyNo) { all.signed.inSignedOnlyNo(it) }
        val saysItself = from.saysItself?.let { inApprovalSaysItself(it) } ?: 0
        val changes = places(from.changes) { inApprovalChangeRow(it) }
        val things = places(from.things) { inApprovalSwitch(it) }
        val lengths = places(from.lengths) { all.signed.inSignedChoice(it) }
        val length = from.length?.let { text(it) } ?: 0
        val yes = from.yes?.let { inApprovalYes(it) } ?: 0
        val noYes = from.noYes?.let { inApprovalNoYes(it) } ?: 0
        val vault = from.vault?.let { inApprovalVaultPlace(it) } ?: 0
        FlatInApprovalSigned.startInApprovalSigned(to)
        FlatInApprovalSigned.addFacts(to, facts)
        FlatInApprovalSigned.addOnlyNo(to, onlyNo)
        FlatInApprovalSigned.addSaysItself(to, saysItself)
        FlatInApprovalSigned.addChanges(to, changes)
        FlatInApprovalSigned.addNoDoes(to, from.noDoes.ordinal)
        FlatInApprovalSigned.addThings(to, things)
        FlatInApprovalSigned.addLengths(to, lengths)
        FlatInApprovalSigned.addLength(to, length)
        FlatInApprovalSigned.addYes(to, yes)
        FlatInApprovalSigned.addNoYes(to, noYes)
        FlatInApprovalSigned.addVault(to, vault)
        return FlatInApprovalSigned.endInApprovalSigned(to)
    }

    fun inApprovalSaysItself(from: SaysItselfOfApproval): Int {
        val title = from.title?.let { inApprovalCardText(it) } ?: 0
        val explanation = from.explanation?.let { inApprovalLabeled(it) } ?: 0
        val changes = from.changes?.let { inApprovalLabeled(it) } ?: 0
        val warnings = places(from.warnings) { inApprovalCardText(it) }
        val comparison = from.comparison?.let { inApprovalComparison(it) } ?: 0
        val capabilities = places(from.capabilities) { inApprovalFact(it) }
        val preview = from.preview?.let { inApprovalLabeled(it) } ?: 0
        val source = from.source?.let { inApprovalSource(it) } ?: 0
        val dryRun = from.dryRun?.let { inApprovalDryRun(it) } ?: 0
        val facts = places(from.facts) { inApprovalFact(it) }
        FlatInApprovalSaysItself.startInApprovalSaysItself(to)
        FlatInApprovalSaysItself.addTitle(to, title)
        FlatInApprovalSaysItself.addExplanation(to, explanation)
        FlatInApprovalSaysItself.addChanges(to, changes)
        FlatInApprovalSaysItself.addWarnings(to, warnings)
        FlatInApprovalSaysItself.addComparison(to, comparison)
        FlatInApprovalSaysItself.addCapabilities(to, capabilities)
        FlatInApprovalSaysItself.addPreview(to, preview)
        FlatInApprovalSaysItself.addSource(to, source)
        FlatInApprovalSaysItself.addDryRun(to, dryRun)
        FlatInApprovalSaysItself.addFacts(to, facts)
        return FlatInApprovalSaysItself.endInApprovalSaysItself(to)
    }

    fun inApprovalChangeRow(from: ChangeRowOfApproval): Int {
        val words = from.words?.let { inApprovalChangeWords(it) } ?: 0
        val changedBy = from.changedBy?.let { inApprovalChangedBy(it) } ?: 0
        FlatInApprovalChangeRow.startInApprovalChangeRow(to)
        FlatInApprovalChangeRow.addChange(to, from.change)
        FlatInApprovalChangeRow.addLoosens(to, from.loosens)
        FlatInApprovalChangeRow.addWords(to, words)
        FlatInApprovalChangeRow.addChangedBy(to, changedBy)
        return FlatInApprovalChangeRow.endInApprovalChangeRow(to)
    }

    fun inApprovalChangeWords(from: ChangeWordsOfApproval): Int {
        val module = places(from.module) { inApprovalPart(it) }
        val title = places(from.title) { inApprovalPart(it) }
        val itsFrom = places(from.from) { inApprovalPart(it) }
        val itsTo = places(from.to) { inApprovalPart(it) }
        FlatInApprovalChangeWords.startInApprovalChangeWords(to)
        FlatInApprovalChangeWords.addModule(to, module)
        FlatInApprovalChangeWords.addTitle(to, title)
        FlatInApprovalChangeWords.addFrom(to, itsFrom)
        FlatInApprovalChangeWords.addTo(to, itsTo)
        return FlatInApprovalChangeWords.endInApprovalChangeWords(to)
    }

    fun inApprovalChangedBy(from: ChangedByOfApproval): Int {
        val authors = places(from.authors) { inApprovalAuthor(it) }
        FlatInApprovalChangedBy.startInApprovalChangedBy(to)
        FlatInApprovalChangedBy.addAuthors(to, authors)
        FlatInApprovalChangedBy.addOthers(to, from.others)
        return FlatInApprovalChangedBy.endInApprovalChangedBy(to)
    }

    fun inApprovalAuthor(from: AuthorOfApproval): Int {
        val who = inApprovalWho(from.who)
        val wrote = from.wrote?.let { inApprovalCardText(it) } ?: 0
        FlatInApprovalAuthor.startInApprovalAuthor(to)
        FlatInApprovalAuthor.addWho(to, who)
        FlatInApprovalAuthor.addByCommand(to, from.byCommand)
        FlatInApprovalAuthor.addWrote(to, wrote)
        return FlatInApprovalAuthor.endInApprovalAuthor(to)
    }

    fun inApprovalSwitch(from: SwitchOfApproval): Int {
        val id = from.id?.let { text(it) } ?: 0
        val staysOff = from.staysOff?.let { inApprovalStaysOff(it) } ?: 0
        val leftOut = from.leftOut?.let { all.wire.vaultCode(it) } ?: 0
        FlatInApprovalSwitch.startInApprovalSwitch(to)
        FlatInApprovalSwitch.addId(to, id)
        FlatInApprovalSwitch.addIsOn(to, from.isOn)
        FlatInApprovalSwitch.addCanChange(to, from.canChange)
        FlatInApprovalSwitch.addStaysOff(to, staysOff)
        FlatInApprovalSwitch.addLeftOut(to, leftOut)
        return FlatInApprovalSwitch.endInApprovalSwitch(to)
    }

    fun inApprovalStaysOff(from: StaysOffOfApproval): Int = when (from) {
        is StaysOffOfApproval.CannotBeAllowed -> {
            val why = all.signed.inSignedOnlyNo(from.why)
            FlatInApprovalStaysOff.startInApprovalStaysOff(to)
            FlatInApprovalStaysOff.addVariant(to, FlatInApprovalStaysOffVariant.CannotBeAllowed)
            FlatInApprovalStaysOff.addWhy(to, why)
            FlatInApprovalStaysOff.endInApprovalStaysOff(to)
        }
        StaysOffOfApproval.Over -> {
            FlatInApprovalStaysOff.startInApprovalStaysOff(to)
            FlatInApprovalStaysOff.addVariant(to, FlatInApprovalStaysOffVariant.Over)
            FlatInApprovalStaysOff.endInApprovalStaysOff(to)
        }
    }

    fun inApprovalYes(from: YesOfApproval): Int {
        val choice = all.signed.inSignedChoice(from.choice)
        val things = places(from.things) { text(it) }
        FlatInApprovalYes.startInApprovalYes(to)
        FlatInApprovalYes.addChoice(to, choice)
        FlatInApprovalYes.addThings(to, things)
        FlatInApprovalYes.addIsArmed(to, from.isArmed)
        return FlatInApprovalYes.endInApprovalYes(to)
    }

    fun inApprovalNoYes(from: NoYesOfApproval): Int = when (from) {
        NoYesOfApproval.OnlyNo -> {
            FlatInApprovalNoYes.startInApprovalNoYes(to)
            FlatInApprovalNoYes.addVariant(to, FlatInApprovalNoYesVariant.OnlyNo)
            FlatInApprovalNoYes.endInApprovalNoYes(to)
        }
        NoYesOfApproval.WordsNotReadable -> {
            FlatInApprovalNoYes.startInApprovalNoYes(to)
            FlatInApprovalNoYes.addVariant(to, FlatInApprovalNoYesVariant.WordsNotReadable)
            FlatInApprovalNoYes.endInApprovalNoYes(to)
        }
        NoYesOfApproval.NoComputerName -> {
            FlatInApprovalNoYes.startInApprovalNoYes(to)
            FlatInApprovalNoYes.addVariant(to, FlatInApprovalNoYesVariant.NoComputerName)
            FlatInApprovalNoYes.endInApprovalNoYes(to)
        }
        is NoYesOfApproval.VaultRefused -> {
            val code = all.wire.vaultCode(from.code)
            FlatInApprovalNoYes.startInApprovalNoYes(to)
            FlatInApprovalNoYes.addVariant(to, FlatInApprovalNoYesVariant.VaultRefused)
            FlatInApprovalNoYes.addCode(to, code)
            FlatInApprovalNoYes.endInApprovalNoYes(to)
        }
        NoYesOfApproval.RequestOver -> {
            FlatInApprovalNoYes.startInApprovalNoYes(to)
            FlatInApprovalNoYes.addVariant(to, FlatInApprovalNoYesVariant.RequestOver)
            FlatInApprovalNoYes.endInApprovalNoYes(to)
        }
        NoYesOfApproval.ComputerTooOld -> {
            FlatInApprovalNoYes.startInApprovalNoYes(to)
            FlatInApprovalNoYes.addVariant(to, FlatInApprovalNoYesVariant.ComputerTooOld)
            FlatInApprovalNoYes.endInApprovalNoYes(to)
        }
        NoYesOfApproval.NotReadYet -> {
            FlatInApprovalNoYes.startInApprovalNoYes(to)
            FlatInApprovalNoYes.addVariant(to, FlatInApprovalNoYesVariant.NotReadYet)
            FlatInApprovalNoYes.endInApprovalNoYes(to)
        }
        is NoYesOfApproval.NotHere -> {
            val why = inApprovalNotHere(from.why)
            FlatInApprovalNoYes.startInApprovalNoYes(to)
            FlatInApprovalNoYes.addVariant(to, FlatInApprovalNoYesVariant.NotHere)
            FlatInApprovalNoYes.addWhy(to, why)
            FlatInApprovalNoYes.endInApprovalNoYes(to)
        }
        is NoYesOfApproval.NothingOn -> {
            FlatInApprovalNoYes.startInApprovalNoYes(to)
            FlatInApprovalNoYes.addVariant(to, FlatInApprovalNoYesVariant.NothingOn)
            FlatInApprovalNoYes.addNothingOnWhy(to, from.why.ordinal)
            FlatInApprovalNoYes.endInApprovalNoYes(to)
        }
    }

    fun inApprovalVaultPlace(from: VaultPlaceOfApproval): Int {
        val id = from.id?.let { text(it) } ?: 0
        val name = from.name?.let { text(it) } ?: 0
        FlatInApprovalVaultPlace.startInApprovalVaultPlace(to)
        FlatInApprovalVaultPlace.addId(to, id)
        FlatInApprovalVaultPlace.addName(to, name)
        return FlatInApprovalVaultPlace.endInApprovalVaultPlace(to)
    }

    fun inApprovalLine(from: LineOfApproval): Int = when (from) {
        LineOfApproval.Changed -> {
            FlatInApprovalLine.startInApprovalLine(to)
            FlatInApprovalLine.addVariant(to, FlatInApprovalLineVariant.Changed)
            FlatInApprovalLine.endInApprovalLine(to)
        }
        is LineOfApproval.ChoicesGone -> {
            val names = places(from.names) { inApprovalCardText(it) }
            FlatInApprovalLine.startInApprovalLine(to)
            FlatInApprovalLine.addVariant(to, FlatInApprovalLineVariant.ChoicesGone)
            FlatInApprovalLine.addNames(to, names)
            FlatInApprovalLine.addMore(to, from.more)
            FlatInApprovalLine.endInApprovalLine(to)
        }
        LineOfApproval.Replaced -> {
            FlatInApprovalLine.startInApprovalLine(to)
            FlatInApprovalLine.addVariant(to, FlatInApprovalLineVariant.Replaced)
            FlatInApprovalLine.endInApprovalLine(to)
        }
        LineOfApproval.TextChanged -> {
            FlatInApprovalLine.startInApprovalLine(to)
            FlatInApprovalLine.addVariant(to, FlatInApprovalLineVariant.TextChanged)
            FlatInApprovalLine.endInApprovalLine(to)
        }
        is LineOfApproval.WrongChoices -> {
            val section = text(from.section)
            FlatInApprovalLine.startInApprovalLine(to)
            FlatInApprovalLine.addVariant(to, FlatInApprovalLineVariant.WrongChoices)
            FlatInApprovalLine.addSection(to, section)
            FlatInApprovalLine.endInApprovalLine(to)
        }
        LineOfApproval.NothingApproved -> {
            FlatInApprovalLine.startInApprovalLine(to)
            FlatInApprovalLine.addVariant(to, FlatInApprovalLineVariant.NothingApproved)
            FlatInApprovalLine.endInApprovalLine(to)
        }
        LineOfApproval.ConfirmationNowNeeded -> {
            FlatInApprovalLine.startInApprovalLine(to)
            FlatInApprovalLine.addVariant(to, FlatInApprovalLineVariant.ConfirmationNowNeeded)
            FlatInApprovalLine.endInApprovalLine(to)
        }
        is LineOfApproval.NoCheck -> {
            FlatInApprovalLine.startInApprovalLine(to)
            FlatInApprovalLine.addVariant(to, FlatInApprovalLineVariant.NoCheck)
            FlatInApprovalLine.addWhy(to, from.why.ordinal)
            FlatInApprovalLine.endInApprovalLine(to)
        }
        LineOfApproval.NotOffered -> {
            FlatInApprovalLine.startInApprovalLine(to)
            FlatInApprovalLine.addVariant(to, FlatInApprovalLineVariant.NotOffered)
            FlatInApprovalLine.endInApprovalLine(to)
        }
        LineOfApproval.PhoneNotAccepted -> {
            FlatInApprovalLine.startInApprovalLine(to)
            FlatInApprovalLine.addVariant(to, FlatInApprovalLineVariant.PhoneNotAccepted)
            FlatInApprovalLine.endInApprovalLine(to)
        }
        LineOfApproval.YesNotAccepted -> {
            FlatInApprovalLine.startInApprovalLine(to)
            FlatInApprovalLine.addVariant(to, FlatInApprovalLineVariant.YesNotAccepted)
            FlatInApprovalLine.endInApprovalLine(to)
        }
        LineOfApproval.NotAnswered -> {
            FlatInApprovalLine.startInApprovalLine(to)
            FlatInApprovalLine.addVariant(to, FlatInApprovalLineVariant.NotAnswered)
            FlatInApprovalLine.endInApprovalLine(to)
        }
        LineOfApproval.NotSent -> {
            FlatInApprovalLine.startInApprovalLine(to)
            FlatInApprovalLine.addVariant(to, FlatInApprovalLineVariant.NotSent)
            FlatInApprovalLine.endInApprovalLine(to)
        }
        is LineOfApproval.Signed -> {
            val line = inApprovalSignedLine(from.line)
            FlatInApprovalLine.startInApprovalLine(to)
            FlatInApprovalLine.addVariant(to, FlatInApprovalLineVariant.Signed)
            FlatInApprovalLine.addLine(to, line)
            FlatInApprovalLine.endInApprovalLine(to)
        }
    }

    fun inApprovalSignedLine(from: SignedLineOfApproval): Int = when (from) {
        SignedLineOfApproval.ChangedMeanwhile -> {
            FlatInApprovalSignedLine.startInApprovalSignedLine(to)
            FlatInApprovalSignedLine.addVariant(to, FlatInApprovalSignedLineVariant.ChangedMeanwhile)
            FlatInApprovalSignedLine.endInApprovalSignedLine(to)
        }
        SignedLineOfApproval.WrongSignature -> {
            FlatInApprovalSignedLine.startInApprovalSignedLine(to)
            FlatInApprovalSignedLine.addVariant(to, FlatInApprovalSignedLineVariant.WrongSignature)
            FlatInApprovalSignedLine.endInApprovalSignedLine(to)
        }
        SignedLineOfApproval.CannotBeWritten -> {
            FlatInApprovalSignedLine.startInApprovalSignedLine(to)
            FlatInApprovalSignedLine.addVariant(to, FlatInApprovalSignedLineVariant.CannotBeWritten)
            FlatInApprovalSignedLine.endInApprovalSignedLine(to)
        }
        is SignedLineOfApproval.Time -> {
            val timing = all.signed.inSignedTiming(from.timing)
            FlatInApprovalSignedLine.startInApprovalSignedLine(to)
            FlatInApprovalSignedLine.addVariant(to, FlatInApprovalSignedLineVariant.Time)
            FlatInApprovalSignedLine.addTiming(to, timing)
            FlatInApprovalSignedLine.endInApprovalSignedLine(to)
        }
        SignedLineOfApproval.NotVerified -> {
            FlatInApprovalSignedLine.startInApprovalSignedLine(to)
            FlatInApprovalSignedLine.addVariant(to, FlatInApprovalSignedLineVariant.NotVerified)
            FlatInApprovalSignedLine.endInApprovalSignedLine(to)
        }
        SignedLineOfApproval.TapNotSetUp -> {
            FlatInApprovalSignedLine.startInApprovalSignedLine(to)
            FlatInApprovalSignedLine.addVariant(to, FlatInApprovalSignedLineVariant.TapNotSetUp)
            FlatInApprovalSignedLine.endInApprovalSignedLine(to)
        }
        is SignedLineOfApproval.VaultNotAllowed -> {
            val granted = places(from.granted) { text(it) }
            val refused = places(from.refused) { inApprovalLeftOut(it) }
            FlatInApprovalSignedLine.startInApprovalSignedLine(to)
            FlatInApprovalSignedLine.addVariant(to, FlatInApprovalSignedLineVariant.VaultNotAllowed)
            FlatInApprovalSignedLine.addGranted(to, granted)
            FlatInApprovalSignedLine.addRefused(to, refused)
            FlatInApprovalSignedLine.endInApprovalSignedLine(to)
        }
        is SignedLineOfApproval.VaultRefused -> {
            val code = all.wire.vaultCode(from.code)
            FlatInApprovalSignedLine.startInApprovalSignedLine(to)
            FlatInApprovalSignedLine.addVariant(to, FlatInApprovalSignedLineVariant.VaultRefused)
            FlatInApprovalSignedLine.addCode(to, code)
            FlatInApprovalSignedLine.endInApprovalSignedLine(to)
        }
        SignedLineOfApproval.VaultNotReached -> {
            FlatInApprovalSignedLine.startInApprovalSignedLine(to)
            FlatInApprovalSignedLine.addVariant(to, FlatInApprovalSignedLineVariant.VaultNotReached)
            FlatInApprovalSignedLine.endInApprovalSignedLine(to)
        }
    }

    fun inApprovalLeftOut(from: LeftOutOfApproval): Int {
        val request = text(from.request)
        val code = all.wire.vaultCode(from.code)
        FlatInApprovalLeftOut.startInApprovalLeftOut(to)
        FlatInApprovalLeftOut.addRequest(to, request)
        FlatInApprovalLeftOut.addCode(to, code)
        return FlatInApprovalLeftOut.endInApprovalLeftOut(to)
    }

    fun inApprovalOpenedText(from: OpenedTextOfApproval): Int {
        val paragraphs = places(from.paragraphs) { inApprovalParagraph(it) }
        FlatInApprovalOpenedText.startInApprovalOpenedText(to)
        FlatInApprovalOpenedText.addNumber(to, from.number.number)
        FlatInApprovalOpenedText.addParagraphs(to, paragraphs)
        return FlatInApprovalOpenedText.endInApprovalOpenedText(to)
    }

    fun inApprovalPathStep(from: PathStepOfApproval): Int {
        val parts = places(from.parts) { inApprovalPart(it) }
        FlatInApprovalPathStep.startInApprovalPathStep(to)
        FlatInApprovalPathStep.addParts(to, parts)
        return FlatInApprovalPathStep.endInApprovalPathStep(to)
    }
}
