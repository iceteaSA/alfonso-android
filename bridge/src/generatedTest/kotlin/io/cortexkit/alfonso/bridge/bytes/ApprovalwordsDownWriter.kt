// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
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
import io.cortexkit.alfonso.bridge.flat.PairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue as FlatPairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue
import io.cortexkit.alfonso.bridge.flat.PairOfInSentencesSentenceAndInSentencesSentence as FlatPairOfInSentencesSentenceAndInSentencesSentence
import io.cortexkit.alfonso.bridge.flat.PairOfInSentencesSentenceAndListNamed14InOrder as FlatPairOfInSentencesSentenceAndListNamed14InOrder
import io.cortexkit.alfonso.bridge.flat.PairOfListNamed582InOrderAndListNamed582InOrder as FlatPairOfListNamed582InOrderAndListNamed582InOrder
import io.cortexkit.alfonso.bridge.sentences.Sentence as SentenceOfSentences

/** Each function puts one value into the buffer and returns its place there. */
internal class ApprovalwordsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inApprovalwordsCheckWords(from: CheckWordsOfApprovalwords): Int {
        val title = inApprovalwordsCheckTitle(from.title)
        val line = all.sentences.inSentencesSentence(from.line)
        FlatInApprovalwordsCheckWords.startInApprovalwordsCheckWords(to)
        FlatInApprovalwordsCheckWords.addTitle(to, title)
        FlatInApprovalwordsCheckWords.addLine(to, line)
        return FlatInApprovalwordsCheckWords.endInApprovalwordsCheckWords(to)
    }

    fun inApprovalwordsCheckTitle(from: CheckTitleOfApprovalwords): Int = when (from) {
        is CheckTitleOfApprovalwords.Card -> {
            val title = all.approval.inApprovalCardText(from.title)
            FlatInApprovalwordsCheckTitle.startInApprovalwordsCheckTitle(to)
            FlatInApprovalwordsCheckTitle.addVariant(to, FlatInApprovalwordsCheckTitleVariant.Card)
            FlatInApprovalwordsCheckTitle.addTitle(to, title)
            FlatInApprovalwordsCheckTitle.endInApprovalwordsCheckTitle(to)
        }
        is CheckTitleOfApprovalwords.App -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatInApprovalwordsCheckTitle.startInApprovalwordsCheckTitle(to)
            FlatInApprovalwordsCheckTitle.addVariant(to, FlatInApprovalwordsCheckTitleVariant.App)
            FlatInApprovalwordsCheckTitle.addSentence(to, sentence)
            FlatInApprovalwordsCheckTitle.endInApprovalwordsCheckTitle(to)
        }
    }

    fun inApprovalwordsGlanceWords(from: GlanceWordsOfApprovalwords): Int {
        val card = from.card?.let { all.bytes.approvalCard(it) } ?: 0
        val above = all.sentences.inSentencesSentence(from.above)
        val line = inApprovalwordsHeadline(from.line)
        val place = all.sentences.inSentencesSentence(from.place)
        val askedOn = from.askedOn?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsGlanceWords.startInApprovalwordsGlanceWords(to)
        FlatInApprovalwordsGlanceWords.addCard(to, card)
        FlatInApprovalwordsGlanceWords.addAbove(to, above)
        FlatInApprovalwordsGlanceWords.addLine(to, line)
        FlatInApprovalwordsGlanceWords.addPlace(to, place)
        FlatInApprovalwordsGlanceWords.addAskedOn(to, askedOn)
        return FlatInApprovalwordsGlanceWords.endInApprovalwordsGlanceWords(to)
    }

    fun inApprovalwordsHeadline(from: HeadlineOfApprovalwords): Int = when (from) {
        is HeadlineOfApprovalwords.Card -> {
            val title = all.approval.inApprovalCardText(from.title)
            FlatInApprovalwordsHeadline.startInApprovalwordsHeadline(to)
            FlatInApprovalwordsHeadline.addVariant(to, FlatInApprovalwordsHeadlineVariant.Card)
            FlatInApprovalwordsHeadline.addTitle(to, title)
            FlatInApprovalwordsHeadline.endInApprovalwordsHeadline(to)
        }
        is HeadlineOfApprovalwords.App -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatInApprovalwordsHeadline.startInApprovalwordsHeadline(to)
            FlatInApprovalwordsHeadline.addVariant(to, FlatInApprovalwordsHeadlineVariant.App)
            FlatInApprovalwordsHeadline.addSentence(to, sentence)
            FlatInApprovalwordsHeadline.endInApprovalwordsHeadline(to)
        }
    }

    fun inApprovalwordsShown(from: ShownOfApprovalwords): Int {
        val card = from.card?.let { all.bytes.approvalCard(it) } ?: 0
        val head = inApprovalwordsHead(from.head)
        val state = from.state?.let { inApprovalwordsHeading(it) } ?: 0
        val settled = from.settled?.let { inApprovalwordsSettledWords(it) } ?: 0
        val line = from.line?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val question = from.question?.let { inApprovalwordsHeading(it) } ?: 0
        val leftOut = inApprovalwordsLeftOut(from.leftOut)
        val end = from.end?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val continueUntil = from.continueUntil?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val silence = from.silence?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val details = inApprovalwordsDetails(from.details)
        val media = from.media?.let { inApprovalwordsMediaWords(it) } ?: 0
        val spendsFor = places(from.spendsFor) { inApprovalwordsSpendsFor(it) }
        val lookalikes = from.lookalikes?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val field = from.field?.let { inApprovalwordsFieldWords(it) } ?: 0
        val sections = places(from.sections) { inApprovalwordsSectionWords(it) }
        val ticks = from.ticks?.let { inApprovalwordsTicksWords(it) } ?: 0
        val toRead = from.toRead?.let { inApprovalwordsTextWords(it) } ?: 0
        val programs = from.programs?.let { inApprovalwordsProgramWords(it) } ?: 0
        val options = places(from.options) { inApprovalwordsOptionWords(it) }
        val folderChoice = from.folderChoice?.let { inApprovalwordsFolderWords(it) } ?: 0
        val onlyDecline = from.onlyDecline?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val danger = from.danger?.let { inApprovalwordsHeading(it) } ?: 0
        val signed = from.signed?.let { inApprovalwordsSignedWords(it) } ?: 0
        val keyNote = from.keyNote?.let { inApprovalwordsNoteWords(it) } ?: 0
        val tryAgain = from.tryAgain?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val sendAgain = from.sendAgain?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val openPermissions = from.openPermissions?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsShown.startInApprovalwordsShown(to)
        FlatInApprovalwordsShown.addCard(to, card)
        FlatInApprovalwordsShown.addHead(to, head)
        FlatInApprovalwordsShown.addState(to, state)
        FlatInApprovalwordsShown.addSettled(to, settled)
        FlatInApprovalwordsShown.addLine(to, line)
        FlatInApprovalwordsShown.addQuestion(to, question)
        FlatInApprovalwordsShown.addLeftOut(to, leftOut)
        FlatInApprovalwordsShown.addEnd(to, end)
        FlatInApprovalwordsShown.addContinueUntil(to, continueUntil)
        FlatInApprovalwordsShown.addSilence(to, silence)
        FlatInApprovalwordsShown.addDetails(to, details)
        FlatInApprovalwordsShown.addMedia(to, media)
        FlatInApprovalwordsShown.addSpendsFor(to, spendsFor)
        FlatInApprovalwordsShown.addLookalikes(to, lookalikes)
        FlatInApprovalwordsShown.addField(to, field)
        FlatInApprovalwordsShown.addSections(to, sections)
        FlatInApprovalwordsShown.addTicks(to, ticks)
        FlatInApprovalwordsShown.addToRead(to, toRead)
        FlatInApprovalwordsShown.addPrograms(to, programs)
        FlatInApprovalwordsShown.addOptions(to, options)
        FlatInApprovalwordsShown.addFolderChoice(to, folderChoice)
        FlatInApprovalwordsShown.addOnlyDecline(to, onlyDecline)
        FlatInApprovalwordsShown.addDanger(to, danger)
        FlatInApprovalwordsShown.addSigned(to, signed)
        FlatInApprovalwordsShown.addKeyNote(to, keyNote)
        FlatInApprovalwordsShown.addTryAgain(to, tryAgain)
        FlatInApprovalwordsShown.addSendAgain(to, sendAgain)
        FlatInApprovalwordsShown.addOpenPermissions(to, openPermissions)
        return FlatInApprovalwordsShown.endInApprovalwordsShown(to)
    }

    fun inApprovalwordsHead(from: HeadOfApprovalwords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val work = from.work?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val place = all.sentences.inSentencesSentence(from.place)
        val askedOn = from.askedOn?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val filedBy = from.filedBy?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsHead.startInApprovalwordsHead(to)
        FlatInApprovalwordsHead.addTitle(to, title)
        FlatInApprovalwordsHead.addWork(to, work)
        FlatInApprovalwordsHead.addPlace(to, place)
        FlatInApprovalwordsHead.addAskedOn(to, askedOn)
        FlatInApprovalwordsHead.addFiledBy(to, filedBy)
        return FlatInApprovalwordsHead.endInApprovalwordsHead(to)
    }

    fun inApprovalwordsHeading(from: HeadingOfApprovalwords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val line = from.line?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val spoken = from.spoken?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsHeading.startInApprovalwordsHeading(to)
        FlatInApprovalwordsHeading.addTitle(to, title)
        FlatInApprovalwordsHeading.addLine(to, line)
        FlatInApprovalwordsHeading.addSpoken(to, spoken)
        return FlatInApprovalwordsHeading.endInApprovalwordsHeading(to)
    }

    fun inApprovalwordsSettledWords(from: SettledWordsOfApprovalwords): Int {
        val at = from.at?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val alwaysAllowed = from.alwaysAllowed?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val replaced = from.replaced?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val openNewer = from.openNewer?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsSettledWords.startInApprovalwordsSettledWords(to)
        FlatInApprovalwordsSettledWords.addAt(to, at)
        FlatInApprovalwordsSettledWords.addAlwaysAllowed(to, alwaysAllowed)
        FlatInApprovalwordsSettledWords.addReplaced(to, replaced)
        FlatInApprovalwordsSettledWords.addOpenNewer(to, openNewer)
        return FlatInApprovalwordsSettledWords.endInApprovalwordsSettledWords(to)
    }

    fun inApprovalwordsLeftOut(from: LeftOutOfApprovalwords): Int {
        val heading = from.heading?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val command = from.command?.let { text(it) } ?: 0
        val paths = places(from.paths) { text(it) }
        val pattern = from.pattern?.let { text(it) } ?: 0
        FlatInApprovalwordsLeftOut.startInApprovalwordsLeftOut(to)
        FlatInApprovalwordsLeftOut.addHeading(to, heading)
        FlatInApprovalwordsLeftOut.addCommand(to, command)
        FlatInApprovalwordsLeftOut.addPaths(to, paths)
        FlatInApprovalwordsLeftOut.addPattern(to, pattern)
        return FlatInApprovalwordsLeftOut.endInApprovalwordsLeftOut(to)
    }

    fun inApprovalwordsDetails(from: DetailsOfApprovalwords): Int {
        val inTheirWords = from.inTheirWords?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val keepsRunning = from.keepsRunning?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val source = from.source?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val trial = from.trial?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val signIn = from.signIn?.let { inApprovalwordsHeading(it) } ?: 0
        val comparison = from.comparison?.let { inApprovalwordsComparisonWords(it) } ?: 0
        val capabilities = from.capabilities?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsDetails.startInApprovalwordsDetails(to)
        FlatInApprovalwordsDetails.addInTheirWords(to, inTheirWords)
        FlatInApprovalwordsDetails.addKeepsRunning(to, keepsRunning)
        FlatInApprovalwordsDetails.addSource(to, source)
        FlatInApprovalwordsDetails.addTrial(to, trial)
        FlatInApprovalwordsDetails.addSignIn(to, signIn)
        FlatInApprovalwordsDetails.addComparison(to, comparison)
        FlatInApprovalwordsDetails.addCapabilities(to, capabilities)
        return FlatInApprovalwordsDetails.endInApprovalwordsDetails(to)
    }

    fun inApprovalwordsComparisonWords(from: ComparisonWordsOfApprovalwords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val rows = places(from.rows) { all.bytes.approvalSentenceSlot(it) }
        val rest = all.sentences.inSentencesSentence(from.rest)
        FlatInApprovalwordsComparisonWords.startInApprovalwordsComparisonWords(to)
        FlatInApprovalwordsComparisonWords.addTitle(to, title)
        FlatInApprovalwordsComparisonWords.addRows(to, rows)
        FlatInApprovalwordsComparisonWords.addRest(to, rest)
        return FlatInApprovalwordsComparisonWords.endInApprovalwordsComparisonWords(to)
    }

    fun inApprovalwordsMediaWords(from: MediaWordsOfApprovalwords): Int {
        val kind = all.sentences.inSentencesSentence(from.kind)
        val model = inApprovalwordsLabelledWords(from.model)
        val cost = inApprovalwordsLabelledWords(from.cost)
        val project = from.project?.let { inApprovalwordsLabelledWords(it) } ?: 0
        val askedBy = inApprovalwordsLabelledWords(from.askedBy)
        val crossedTitle = from.crossedTitle?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val crossed = places(from.crossed) { inApprovalwordsCrossedRow(it) }
        val mayCostMore = from.mayCostMore?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val onlyThisOne = from.onlyThisOne?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsMediaWords.startInApprovalwordsMediaWords(to)
        FlatInApprovalwordsMediaWords.addKind(to, kind)
        FlatInApprovalwordsMediaWords.addModel(to, model)
        FlatInApprovalwordsMediaWords.addCost(to, cost)
        FlatInApprovalwordsMediaWords.addProject(to, project)
        FlatInApprovalwordsMediaWords.addAskedBy(to, askedBy)
        FlatInApprovalwordsMediaWords.addCrossedTitle(to, crossedTitle)
        FlatInApprovalwordsMediaWords.addCrossed(to, crossed)
        FlatInApprovalwordsMediaWords.addMayCostMore(to, mayCostMore)
        FlatInApprovalwordsMediaWords.addOnlyThisOne(to, onlyThisOne)
        return FlatInApprovalwordsMediaWords.endInApprovalwordsMediaWords(to)
    }

    fun inApprovalwordsLabelledWords(from: LabelledWordsOfApprovalwords): Int {
        val label = all.sentences.inSentencesSentence(from.label)
        val value = all.sentences.inSentencesSentence(from.value)
        FlatInApprovalwordsLabelledWords.startInApprovalwordsLabelledWords(to)
        FlatInApprovalwordsLabelledWords.addLabel(to, label)
        FlatInApprovalwordsLabelledWords.addValue(to, value)
        return FlatInApprovalwordsLabelledWords.endInApprovalwordsLabelledWords(to)
    }

    fun inApprovalwordsCrossedRow(from: CrossedRowOfApprovalwords): Int {
        val covers = inApprovalwordsCovers(from.covers)
        val title = all.sentences.inSentencesSentence(from.title)
        val amounts = all.sentences.inSentencesSentence(from.amounts)
        FlatInApprovalwordsCrossedRow.startInApprovalwordsCrossedRow(to)
        FlatInApprovalwordsCrossedRow.addCovers(to, covers)
        FlatInApprovalwordsCrossedRow.addTitle(to, title)
        FlatInApprovalwordsCrossedRow.addAmounts(to, amounts)
        return FlatInApprovalwordsCrossedRow.endInApprovalwordsCrossedRow(to)
    }

    fun inApprovalwordsCovers(from: CoversOfApprovalwords): Int = when (from) {
        is CoversOfApprovalwords.Fonso -> {
            val id = from.id?.let { text(it) } ?: 0
            FlatInApprovalwordsCovers.startInApprovalwordsCovers(to)
            FlatInApprovalwordsCovers.addVariant(to, FlatInApprovalwordsCoversVariant.Fonso)
            FlatInApprovalwordsCovers.addId(to, id)
            FlatInApprovalwordsCovers.endInApprovalwordsCovers(to)
        }
        is CoversOfApprovalwords.Project -> {
            val id = from.id?.let { text(it) } ?: 0
            FlatInApprovalwordsCovers.startInApprovalwordsCovers(to)
            FlatInApprovalwordsCovers.addVariant(to, FlatInApprovalwordsCoversVariant.Project)
            FlatInApprovalwordsCovers.addId(to, id)
            FlatInApprovalwordsCovers.endInApprovalwordsCovers(to)
        }
        is CoversOfApprovalwords.Workspace -> {
            val id = from.id?.let { text(it) } ?: 0
            FlatInApprovalwordsCovers.startInApprovalwordsCovers(to)
            FlatInApprovalwordsCovers.addVariant(to, FlatInApprovalwordsCoversVariant.Workspace)
            FlatInApprovalwordsCovers.addId(to, id)
            FlatInApprovalwordsCovers.endInApprovalwordsCovers(to)
        }
        CoversOfApprovalwords.SignIn -> {
            FlatInApprovalwordsCovers.startInApprovalwordsCovers(to)
            FlatInApprovalwordsCovers.addVariant(to, FlatInApprovalwordsCoversVariant.SignIn)
            FlatInApprovalwordsCovers.endInApprovalwordsCovers(to)
        }
        CoversOfApprovalwords.Everyone -> {
            FlatInApprovalwordsCovers.startInApprovalwordsCovers(to)
            FlatInApprovalwordsCovers.addVariant(to, FlatInApprovalwordsCoversVariant.Everyone)
            FlatInApprovalwordsCovers.endInApprovalwordsCovers(to)
        }
    }

    fun inApprovalwordsSpendsFor(from: SpendsForOfApprovalwords): Int {
        val covers = inApprovalwordsCovers(from.covers)
        val title = all.sentences.inSentencesSentence(from.title)
        FlatInApprovalwordsSpendsFor.startInApprovalwordsSpendsFor(to)
        FlatInApprovalwordsSpendsFor.addCovers(to, covers)
        FlatInApprovalwordsSpendsFor.addTitle(to, title)
        return FlatInApprovalwordsSpendsFor.endInApprovalwordsSpendsFor(to)
    }

    fun inApprovalwordsFieldWords(from: FieldWordsOfApprovalwords): Int {
        val hint = all.sentences.inSentencesSentence(from.hint)
        val sealed = all.sentences.inSentencesSentence(from.sealed)
        val note = from.note?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsFieldWords.startInApprovalwordsFieldWords(to)
        FlatInApprovalwordsFieldWords.addHint(to, hint)
        FlatInApprovalwordsFieldWords.addSealed(to, sealed)
        FlatInApprovalwordsFieldWords.addNote(to, note)
        return FlatInApprovalwordsFieldWords.endInApprovalwordsFieldWords(to)
    }

    fun inApprovalwordsSectionWords(from: SectionWordsOfApprovalwords): Int {
        val limit = all.sentences.inSentencesSentence(from.limit)
        val missing = from.missing?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val full = from.full?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val rows = places(from.rows) { inApprovalwordsRowWords(it) }
        FlatInApprovalwordsSectionWords.startInApprovalwordsSectionWords(to)
        FlatInApprovalwordsSectionWords.addLimit(to, limit)
        FlatInApprovalwordsSectionWords.addMissing(to, missing)
        FlatInApprovalwordsSectionWords.addFull(to, full)
        FlatInApprovalwordsSectionWords.addRows(to, rows)
        return FlatInApprovalwordsSectionWords.endInApprovalwordsSectionWords(to)
    }

    fun inApprovalwordsRowWords(from: RowWordsOfApprovalwords): Int {
        val staysOut = from.staysOut?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val more = from.more?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val noLongerFollows = from.noLongerFollows?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsRowWords.startInApprovalwordsRowWords(to)
        FlatInApprovalwordsRowWords.addStaysOut(to, staysOut)
        FlatInApprovalwordsRowWords.addMore(to, more)
        FlatInApprovalwordsRowWords.addNoLongerFollows(to, noLongerFollows)
        return FlatInApprovalwordsRowWords.endInApprovalwordsRowWords(to)
    }

    fun inApprovalwordsTicksWords(from: TicksWordsOfApprovalwords): Int {
        val title = from.title?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val reason = from.reason?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val permissions = places(from.permissions) { inApprovalwordsPermissionWords(it) }
        FlatInApprovalwordsTicksWords.startInApprovalwordsTicksWords(to)
        FlatInApprovalwordsTicksWords.addTitle(to, title)
        FlatInApprovalwordsTicksWords.addReason(to, reason)
        FlatInApprovalwordsTicksWords.addPermissions(to, permissions)
        return FlatInApprovalwordsTicksWords.endInApprovalwordsTicksWords(to)
    }

    fun inApprovalwordsPermissionWords(from: PermissionWordsOfApprovalwords): Int {
        val computers = from.computers?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val replaces = from.replaces?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsPermissionWords.startInApprovalwordsPermissionWords(to)
        FlatInApprovalwordsPermissionWords.addComputers(to, computers)
        FlatInApprovalwordsPermissionWords.addReplaces(to, replaces)
        return FlatInApprovalwordsPermissionWords.endInApprovalwordsPermissionWords(to)
    }

    fun inApprovalwordsTextWords(from: TextWordsOfApprovalwords): Int {
        val label = all.sentences.inSentencesSentence(from.label)
        val status = from.status?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val notes = places(from.notes) { all.sentences.inSentencesSentence(it) }
        FlatInApprovalwordsTextWords.startInApprovalwordsTextWords(to)
        FlatInApprovalwordsTextWords.addLabel(to, label)
        FlatInApprovalwordsTextWords.addStatus(to, status)
        FlatInApprovalwordsTextWords.addNotes(to, notes)
        return FlatInApprovalwordsTextWords.endInApprovalwordsTextWords(to)
    }

    fun inApprovalwordsProgramWords(from: ProgramWordsOfApprovalwords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val project = all.sentences.inSentencesSentence(from.project)
        val programs = all.sentences.inSentencesSentence(from.programs)
        val worktrees = from.worktrees?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val note = from.note?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsProgramWords.startInApprovalwordsProgramWords(to)
        FlatInApprovalwordsProgramWords.addTitle(to, title)
        FlatInApprovalwordsProgramWords.addProject(to, project)
        FlatInApprovalwordsProgramWords.addPrograms(to, programs)
        FlatInApprovalwordsProgramWords.addWorktrees(to, worktrees)
        FlatInApprovalwordsProgramWords.addNote(to, note)
        return FlatInApprovalwordsProgramWords.endInApprovalwordsProgramWords(to)
    }

    fun inApprovalwordsOptionWords(from: OptionWordsOfApprovalwords): Int {
        val title = from.title?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val hint = from.hint?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val pale = from.pale?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val thenATap = from.thenATap?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val waits = from.waits?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val permission = from.permission?.let { inApprovalwordsPermissionWords(it) } ?: 0
        FlatInApprovalwordsOptionWords.startInApprovalwordsOptionWords(to)
        FlatInApprovalwordsOptionWords.addInFolderChoice(to, from.inFolderChoice)
        FlatInApprovalwordsOptionWords.addTitle(to, title)
        FlatInApprovalwordsOptionWords.addHint(to, hint)
        FlatInApprovalwordsOptionWords.addPale(to, pale)
        FlatInApprovalwordsOptionWords.addThenATap(to, thenATap)
        FlatInApprovalwordsOptionWords.addWaits(to, waits)
        FlatInApprovalwordsOptionWords.addPermission(to, permission)
        return FlatInApprovalwordsOptionWords.endInApprovalwordsOptionWords(to)
    }

    fun inApprovalwordsFolderWords(from: FolderWordsOfApprovalwords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val parts = places(from.parts) { inApprovalwordsFolderPart(it) }
        val covers = all.sentences.inSentencesSentence(from.covers)
        val button = all.sentences.inSentencesSentence(from.button)
        val option = text(from.option)
        FlatInApprovalwordsFolderWords.startInApprovalwordsFolderWords(to)
        FlatInApprovalwordsFolderWords.addTitle(to, title)
        FlatInApprovalwordsFolderWords.addParts(to, parts)
        FlatInApprovalwordsFolderWords.addCovers(to, covers)
        FlatInApprovalwordsFolderWords.addButton(to, button)
        FlatInApprovalwordsFolderWords.addOption(to, option)
        return FlatInApprovalwordsFolderWords.endInApprovalwordsFolderWords(to)
    }

    fun inApprovalwordsFolderPart(from: FolderPartOfApprovalwords): Int {
        val name = text(from.name)
        val folder = text(from.folder)
        val option = from.option?.let { text(it) } ?: 0
        FlatInApprovalwordsFolderPart.startInApprovalwordsFolderPart(to)
        FlatInApprovalwordsFolderPart.addName(to, name)
        FlatInApprovalwordsFolderPart.addFolder(to, folder)
        FlatInApprovalwordsFolderPart.addOption(to, option)
        FlatInApprovalwordsFolderPart.addIsChosen(to, from.isChosen)
        FlatInApprovalwordsFolderPart.addIsOnPath(to, from.isOnPath)
        return FlatInApprovalwordsFolderPart.endInApprovalwordsFolderPart(to)
    }

    fun inApprovalwordsSignedWords(from: SignedWordsOfApprovalwords): Int {
        val question = inApprovalwordsHeading(from.question)
        val askerNote = from.askerNote?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val requests = places(from.requests) { inApprovalwordsRequestWords(it) }
        val lengths = places(from.lengths) { all.bytes.approvalSentenceSlot(it) }
        val lengthsTitle = from.lengthsTitle?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val reach = from.reach?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val covers = places(from.covers) { all.sentences.inSentencesSentence(it) }
        val lastsLong = from.lastsLong?.let { inApprovalwordsHeading(it) } ?: 0
        val yes = from.yes?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val noYes = places(from.noYes) { all.sentences.inSentencesSentence(it) }
        val openSettings = from.openSettings?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val permissions = places(from.permissions) { inApprovalwordsSignedPermission(it) }
        val settings = from.settings?.let { inApprovalwordsSettingsWords(it) } ?: 0
        val install = from.install?.let { inApprovalwordsInstallWords(it) } ?: 0
        val vault = from.vault?.let { inApprovalwordsVaultWords(it) } ?: 0
        val transfer = from.transfer?.let { inApprovalwordsRecoveryTransferWords(it) } ?: 0
        FlatInApprovalwordsSignedWords.startInApprovalwordsSignedWords(to)
        FlatInApprovalwordsSignedWords.addQuestion(to, question)
        FlatInApprovalwordsSignedWords.addAskerNote(to, askerNote)
        FlatInApprovalwordsSignedWords.addRequests(to, requests)
        FlatInApprovalwordsSignedWords.addLengths(to, lengths)
        FlatInApprovalwordsSignedWords.addLengthsTitle(to, lengthsTitle)
        FlatInApprovalwordsSignedWords.addReach(to, reach)
        FlatInApprovalwordsSignedWords.addCovers(to, covers)
        FlatInApprovalwordsSignedWords.addLastsLong(to, lastsLong)
        FlatInApprovalwordsSignedWords.addYes(to, yes)
        FlatInApprovalwordsSignedWords.addNoYes(to, noYes)
        FlatInApprovalwordsSignedWords.addOpenSettings(to, openSettings)
        FlatInApprovalwordsSignedWords.addPermissions(to, permissions)
        FlatInApprovalwordsSignedWords.addSettings(to, settings)
        FlatInApprovalwordsSignedWords.addInstall(to, install)
        FlatInApprovalwordsSignedWords.addVault(to, vault)
        FlatInApprovalwordsSignedWords.addTransfer(to, transfer)
        return FlatInApprovalwordsSignedWords.endInApprovalwordsSignedWords(to)
    }

    fun inApprovalwordsRequestWords(from: RequestWordsOfApprovalwords): Int {
        val unreadable = from.unreadable?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val switchIt = from.switch?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val destination = from.destination?.let { inApprovalwordsDestinationWords(it) } ?: 0
        val undoable = from.undoable?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val why = from.why?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val expects = from.expects?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val askedFrom = from.askedFrom?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val signsIn = from.signsIn?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val program = from.program?.let { inApprovalwordsRequestProgramWords(it) } ?: 0
        FlatInApprovalwordsRequestWords.startInApprovalwordsRequestWords(to)
        FlatInApprovalwordsRequestWords.addUnreadable(to, unreadable)
        FlatInApprovalwordsRequestWords.addSwitchIt(to, switchIt)
        FlatInApprovalwordsRequestWords.addDestination(to, destination)
        FlatInApprovalwordsRequestWords.addUndoable(to, undoable)
        FlatInApprovalwordsRequestWords.addWhy(to, why)
        FlatInApprovalwordsRequestWords.addExpects(to, expects)
        FlatInApprovalwordsRequestWords.addAskedFrom(to, askedFrom)
        FlatInApprovalwordsRequestWords.addSignsIn(to, signsIn)
        FlatInApprovalwordsRequestWords.addProgram(to, program)
        return FlatInApprovalwordsRequestWords.endInApprovalwordsRequestWords(to)
    }

    fun inApprovalwordsDestinationWords(from: DestinationWordsOfApprovalwords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val keyPlace = from.keyPlace?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsDestinationWords.startInApprovalwordsDestinationWords(to)
        FlatInApprovalwordsDestinationWords.addTitle(to, title)
        FlatInApprovalwordsDestinationWords.addKeyPlace(to, keyPlace)
        return FlatInApprovalwordsDestinationWords.endInApprovalwordsDestinationWords(to)
    }

    fun inApprovalwordsRequestProgramWords(from: RequestProgramWordsOfApprovalwords): Int {
        val path = all.sentences.inSentencesSentence(from.path)
        val file = all.sentences.inSentencesSentence(from.file)
        val arguments = all.sentences.inSentencesSentence(from.arguments)
        val folder = all.sentences.inSentencesSentence(from.folder)
        val computer = all.sentences.inSentencesSentence(from.computer)
        val computerName = all.sentences.inSentencesSentence(from.computerName)
        FlatInApprovalwordsRequestProgramWords.startInApprovalwordsRequestProgramWords(to)
        FlatInApprovalwordsRequestProgramWords.addPath(to, path)
        FlatInApprovalwordsRequestProgramWords.addFile(to, file)
        FlatInApprovalwordsRequestProgramWords.addArguments(to, arguments)
        FlatInApprovalwordsRequestProgramWords.addFolder(to, folder)
        FlatInApprovalwordsRequestProgramWords.addComputer(to, computer)
        FlatInApprovalwordsRequestProgramWords.addComputerName(to, computerName)
        return FlatInApprovalwordsRequestProgramWords.endInApprovalwordsRequestProgramWords(to)
    }

    fun inApprovalwordsSignedPermission(from: SignedPermissionOfApprovalwords): Int {
        val rows = places(from.rows) { inApprovalwordsPermissionRow(it) }
        val computers = from.computers?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val lasts = from.lasts?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val replaces = from.replaces?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsSignedPermission.startInApprovalwordsSignedPermission(to)
        FlatInApprovalwordsSignedPermission.addRows(to, rows)
        FlatInApprovalwordsSignedPermission.addComputers(to, computers)
        FlatInApprovalwordsSignedPermission.addLasts(to, lasts)
        FlatInApprovalwordsSignedPermission.addReplaces(to, replaces)
        return FlatInApprovalwordsSignedPermission.endInApprovalwordsSignedPermission(to)
    }

    fun inApprovalwordsPermissionRow(from: PermissionRowOfApprovalwords): Int {
        val holder = all.sentences.inSentencesSentence(from.holder)
        val subject = all.sentences.inSentencesSentence(from.subject)
        val unnamed = from.unnamed?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val resource = from.resource?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val effects = places(from.effects) { all.sentences.inSentencesSentence(it) }
        val abilities = places(from.abilities) { all.bytes.approvalSentenceSlot(it) }
        val methods = from.methods?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val destination = from.destination?.let { inApprovalwordsDestinationWords(it) } ?: 0
        val signsIn = from.signsIn?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsPermissionRow.startInApprovalwordsPermissionRow(to)
        FlatInApprovalwordsPermissionRow.addHolder(to, holder)
        FlatInApprovalwordsPermissionRow.addSubject(to, subject)
        FlatInApprovalwordsPermissionRow.addUnnamed(to, unnamed)
        FlatInApprovalwordsPermissionRow.addResource(to, resource)
        FlatInApprovalwordsPermissionRow.addEffects(to, effects)
        FlatInApprovalwordsPermissionRow.addAbilities(to, abilities)
        FlatInApprovalwordsPermissionRow.addMethods(to, methods)
        FlatInApprovalwordsPermissionRow.addDestination(to, destination)
        FlatInApprovalwordsPermissionRow.addSignsIn(to, signsIn)
        return FlatInApprovalwordsPermissionRow.endInApprovalwordsPermissionRow(to)
    }

    fun inApprovalwordsSettingsWords(from: SettingsWordsOfApprovalwords): Int {
        val beforeAndAfter = from.beforeAndAfter?.let { pairOfInSentencesSentenceAndInSentencesSentence(it) } ?: 0
        val changes = places(from.changes) { inApprovalwordsChangeWords(it) }
        val exact = from.exact?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val safety = from.safety?.let { pairOfInSentencesSentenceAndInSentencesSentence(it) } ?: 0
        val replaces = from.replaces?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val policies = places(from.policies) { inApprovalwordsPolicyWords(it) }
        val programsTitle = from.programsTitle?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val starts = places(from.starts) { inApprovalwordsStartWords(it) }
        val filesTitle = from.filesTitle?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val files = places(from.files) { pairOfInSentencesSentenceAndInSentencesSentence(it) }
        val projectsTitle = from.projectsTitle?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val effectsTitle = from.effectsTitle?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val effects = places(from.effects) { all.sentences.inSentencesSentence(it) }
        val modules = places(from.modules) { pairOfInSentencesSentenceAndListNamed14InOrder(it) }
        val rollback = places(from.rollback) { inApprovalwordsRollbackWords(it) }
        val notShown = from.notShown?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val noNote = from.noNote?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsSettingsWords.startInApprovalwordsSettingsWords(to)
        FlatInApprovalwordsSettingsWords.addBeforeAndAfter(to, beforeAndAfter)
        FlatInApprovalwordsSettingsWords.addChanges(to, changes)
        FlatInApprovalwordsSettingsWords.addExact(to, exact)
        FlatInApprovalwordsSettingsWords.addSafety(to, safety)
        FlatInApprovalwordsSettingsWords.addReplaces(to, replaces)
        FlatInApprovalwordsSettingsWords.addPolicies(to, policies)
        FlatInApprovalwordsSettingsWords.addProgramsTitle(to, programsTitle)
        FlatInApprovalwordsSettingsWords.addStarts(to, starts)
        FlatInApprovalwordsSettingsWords.addFilesTitle(to, filesTitle)
        FlatInApprovalwordsSettingsWords.addFiles(to, files)
        FlatInApprovalwordsSettingsWords.addProjectsTitle(to, projectsTitle)
        FlatInApprovalwordsSettingsWords.addEffectsTitle(to, effectsTitle)
        FlatInApprovalwordsSettingsWords.addEffects(to, effects)
        FlatInApprovalwordsSettingsWords.addModules(to, modules)
        FlatInApprovalwordsSettingsWords.addRollback(to, rollback)
        FlatInApprovalwordsSettingsWords.addNotShown(to, notShown)
        FlatInApprovalwordsSettingsWords.addNoNote(to, noNote)
        return FlatInApprovalwordsSettingsWords.endInApprovalwordsSettingsWords(to)
    }

    fun inApprovalwordsChangeWords(from: ChangeWordsOfApprovalwords): Int {
        val module = from.module?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val title = from.title?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val itsFrom = from.from?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val itsTo = from.to?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val values = from.values?.let { pairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue(it) } ?: 0
        val sources = from.sources?.let { pairOfInSentencesSentenceAndInSentencesSentence(it) } ?: 0
        val applies = from.applies?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val loosens = from.loosens?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val changedBy = from.changedBy?.let { inApprovalwordsChangedByWords(it) } ?: 0
        FlatInApprovalwordsChangeWords.startInApprovalwordsChangeWords(to)
        FlatInApprovalwordsChangeWords.addModule(to, module)
        FlatInApprovalwordsChangeWords.addTitle(to, title)
        FlatInApprovalwordsChangeWords.addFrom(to, itsFrom)
        FlatInApprovalwordsChangeWords.addTo(to, itsTo)
        FlatInApprovalwordsChangeWords.addValues(to, values)
        FlatInApprovalwordsChangeWords.addSources(to, sources)
        FlatInApprovalwordsChangeWords.addApplies(to, applies)
        FlatInApprovalwordsChangeWords.addLoosens(to, loosens)
        FlatInApprovalwordsChangeWords.addChangedBy(to, changedBy)
        return FlatInApprovalwordsChangeWords.endInApprovalwordsChangeWords(to)
    }

    fun inApprovalwordsSettingValue(from: SettingValueOfApprovalwords): Int = when (from) {
        is SettingValueOfApprovalwords.App -> {
            val sentence = all.sentences.inSentencesSentence(from.sentence)
            FlatInApprovalwordsSettingValue.startInApprovalwordsSettingValue(to)
            FlatInApprovalwordsSettingValue.addVariant(to, FlatInApprovalwordsSettingValueVariant.App)
            FlatInApprovalwordsSettingValue.addSentence(to, sentence)
            FlatInApprovalwordsSettingValue.endInApprovalwordsSettingValue(to)
        }
        is SettingValueOfApprovalwords.Own -> {
            val text = text(from.text)
            FlatInApprovalwordsSettingValue.startInApprovalwordsSettingValue(to)
            FlatInApprovalwordsSettingValue.addVariant(to, FlatInApprovalwordsSettingValueVariant.Own)
            FlatInApprovalwordsSettingValue.addText(to, text)
            FlatInApprovalwordsSettingValue.endInApprovalwordsSettingValue(to)
        }
    }

    fun inApprovalwordsChangedByWords(from: ChangedByWordsOfApprovalwords): Int {
        val authors = places(from.authors) { inApprovalwordsAuthorWords(it) }
        val others = from.others?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsChangedByWords.startInApprovalwordsChangedByWords(to)
        FlatInApprovalwordsChangedByWords.addAuthors(to, authors)
        FlatInApprovalwordsChangedByWords.addOthers(to, others)
        return FlatInApprovalwordsChangedByWords.endInApprovalwordsChangedByWords(to)
    }

    fun inApprovalwordsAuthorWords(from: AuthorWordsOfApprovalwords): Int {
        val line = all.sentences.inSentencesSentence(from.line)
        val wrote = from.wrote?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsAuthorWords.startInApprovalwordsAuthorWords(to)
        FlatInApprovalwordsAuthorWords.addLine(to, line)
        FlatInApprovalwordsAuthorWords.addWrote(to, wrote)
        return FlatInApprovalwordsAuthorWords.endInApprovalwordsAuthorWords(to)
    }

    fun inApprovalwordsPolicyWords(from: PolicyWordsOfApprovalwords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val note = from.note?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val entries = places(from.entries) { inApprovalwordsEntryWords(it) }
        val programs = from.programs?.let { pairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue(it) } ?: 0
        FlatInApprovalwordsPolicyWords.startInApprovalwordsPolicyWords(to)
        FlatInApprovalwordsPolicyWords.addTitle(to, title)
        FlatInApprovalwordsPolicyWords.addNote(to, note)
        FlatInApprovalwordsPolicyWords.addEntries(to, entries)
        FlatInApprovalwordsPolicyWords.addPrograms(to, programs)
        return FlatInApprovalwordsPolicyWords.endInApprovalwordsPolicyWords(to)
    }

    fun inApprovalwordsEntryWords(from: EntryWordsOfApprovalwords): Int {
        val title = from.title?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val before = from.before?.let { inApprovalwordsSettingValue(it) } ?: 0
        val after = from.after?.let { inApprovalwordsSettingValue(it) } ?: 0
        FlatInApprovalwordsEntryWords.startInApprovalwordsEntryWords(to)
        FlatInApprovalwordsEntryWords.addTitle(to, title)
        FlatInApprovalwordsEntryWords.addBefore(to, before)
        FlatInApprovalwordsEntryWords.addAfter(to, after)
        return FlatInApprovalwordsEntryWords.endInApprovalwordsEntryWords(to)
    }

    fun inApprovalwordsStartWords(from: StartWordsOfApprovalwords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val note = from.note?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val programs = places(from.programs) { pairOfListNamed582InOrderAndListNamed582InOrder(it) }
        FlatInApprovalwordsStartWords.startInApprovalwordsStartWords(to)
        FlatInApprovalwordsStartWords.addTitle(to, title)
        FlatInApprovalwordsStartWords.addNote(to, note)
        FlatInApprovalwordsStartWords.addPrograms(to, programs)
        return FlatInApprovalwordsStartWords.endInApprovalwordsStartWords(to)
    }

    fun inApprovalwordsRollbackWords(from: RollbackWordsOfApprovalwords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val approvedThen = inApprovalwordsSettingValue(from.approvedThen)
        val onDiskNow = inApprovalwordsSettingValue(from.onDiskNow)
        FlatInApprovalwordsRollbackWords.startInApprovalwordsRollbackWords(to)
        FlatInApprovalwordsRollbackWords.addTitle(to, title)
        FlatInApprovalwordsRollbackWords.addApprovedThen(to, approvedThen)
        FlatInApprovalwordsRollbackWords.addOnDiskNow(to, onDiskNow)
        return FlatInApprovalwordsRollbackWords.endInApprovalwordsRollbackWords(to)
    }

    fun inApprovalwordsInstallWords(from: InstallWordsOfApprovalwords): Int {
        val runsOn = all.sentences.inSentencesSentence(from.runsOn)
        val version = all.sentences.inSentencesSentence(from.version)
        val allows = from.allows?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val requests = places(from.requests) { inApprovalwordsInstallRequestWords(it) }
        val saysItself = from.saysItself?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val source = from.source?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val trial = from.trial?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val comparison = from.comparison?.let { inApprovalwordsComparisonWords(it) } ?: 0
        val capabilities = from.capabilities?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsInstallWords.startInApprovalwordsInstallWords(to)
        FlatInApprovalwordsInstallWords.addRunsOn(to, runsOn)
        FlatInApprovalwordsInstallWords.addVersion(to, version)
        FlatInApprovalwordsInstallWords.addAllows(to, allows)
        FlatInApprovalwordsInstallWords.addRequests(to, requests)
        FlatInApprovalwordsInstallWords.addSaysItself(to, saysItself)
        FlatInApprovalwordsInstallWords.addSource(to, source)
        FlatInApprovalwordsInstallWords.addTrial(to, trial)
        FlatInApprovalwordsInstallWords.addComparison(to, comparison)
        FlatInApprovalwordsInstallWords.addCapabilities(to, capabilities)
        return FlatInApprovalwordsInstallWords.endInApprovalwordsInstallWords(to)
    }

    fun inApprovalwordsInstallRequestWords(from: InstallRequestWordsOfApprovalwords): Int {
        val subject = all.sentences.inSentencesSentence(from.subject)
        val destination = inApprovalwordsDestinationWords(from.destination)
        val methods = from.methods?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val lasts = all.sentences.inSentencesSentence(from.lasts)
        FlatInApprovalwordsInstallRequestWords.startInApprovalwordsInstallRequestWords(to)
        FlatInApprovalwordsInstallRequestWords.addSubject(to, subject)
        FlatInApprovalwordsInstallRequestWords.addDestination(to, destination)
        FlatInApprovalwordsInstallRequestWords.addMethods(to, methods)
        FlatInApprovalwordsInstallRequestWords.addLasts(to, lasts)
        return FlatInApprovalwordsInstallRequestWords.endInApprovalwordsInstallRequestWords(to)
    }

    fun inApprovalwordsVaultWords(from: VaultWordsOfApprovalwords): Int {
        val grants = places(from.grants) { all.sentences.inSentencesSentence(it) }
        val askedName = from.askedName?.let { all.sentences.inSentencesSentence(it) } ?: 0
        val lasts = all.sentences.inSentencesSentence(from.lasts)
        FlatInApprovalwordsVaultWords.startInApprovalwordsVaultWords(to)
        FlatInApprovalwordsVaultWords.addGrants(to, grants)
        FlatInApprovalwordsVaultWords.addAskedName(to, askedName)
        FlatInApprovalwordsVaultWords.addLasts(to, lasts)
        return FlatInApprovalwordsVaultWords.endInApprovalwordsVaultWords(to)
    }

    fun inApprovalwordsRecoveryTransferWords(from: RecoveryTransferWordsOfApprovalwords): Int {
        val title = all.sentences.inSentencesSentence(from.title)
        val rows = places(from.rows) { inApprovalwordsHeading(it) }
        FlatInApprovalwordsRecoveryTransferWords.startInApprovalwordsRecoveryTransferWords(to)
        FlatInApprovalwordsRecoveryTransferWords.addTitle(to, title)
        FlatInApprovalwordsRecoveryTransferWords.addRows(to, rows)
        return FlatInApprovalwordsRecoveryTransferWords.endInApprovalwordsRecoveryTransferWords(to)
    }

    fun inApprovalwordsNoteWords(from: NoteWordsOfApprovalwords): Int {
        val note = inApprovalwordsHeading(from.note)
        val openComputer = from.openComputer?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsNoteWords.startInApprovalwordsNoteWords(to)
        FlatInApprovalwordsNoteWords.addNote(to, note)
        FlatInApprovalwordsNoteWords.addOpenComputer(to, openComputer)
        return FlatInApprovalwordsNoteWords.endInApprovalwordsNoteWords(to)
    }

    fun inApprovalwordsVaultHoldWords(from: VaultHoldWordsOfApprovalwords): Int {
        val text = all.sentences.inSentencesSentence(from.text)
        val command = text(from.command)
        FlatInApprovalwordsVaultHoldWords.startInApprovalwordsVaultHoldWords(to)
        FlatInApprovalwordsVaultHoldWords.addText(to, text)
        FlatInApprovalwordsVaultHoldWords.addCommand(to, command)
        return FlatInApprovalwordsVaultHoldWords.endInApprovalwordsVaultHoldWords(to)
    }

    fun inApprovalwordsAskAgainWords(from: AskAgainWordsOfApprovalwords): Int {
        val note = inApprovalwordsHeading(from.note)
        val askAgain = all.sentences.inSentencesSentence(from.askAgain)
        val failed = from.failed?.let { all.sentences.inSentencesSentence(it) } ?: 0
        FlatInApprovalwordsAskAgainWords.startInApprovalwordsAskAgainWords(to)
        FlatInApprovalwordsAskAgainWords.addNote(to, note)
        FlatInApprovalwordsAskAgainWords.addAskAgain(to, askAgain)
        FlatInApprovalwordsAskAgainWords.addFailed(to, failed)
        return FlatInApprovalwordsAskAgainWords.endInApprovalwordsAskAgainWords(to)
    }

    private fun pairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue(from: Pair<SettingValueOfApprovalwords, SettingValueOfApprovalwords>): Int {
        val first = inApprovalwordsSettingValue(from.first)
        val second = inApprovalwordsSettingValue(from.second)
        FlatPairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue.startPairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue(to)
        FlatPairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue.addFirst(to, first)
        FlatPairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue.addSecond(to, second)
        return FlatPairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue.endPairOfInApprovalwordsSettingValueAndInApprovalwordsSettingValue(to)
    }

    private fun pairOfInSentencesSentenceAndInSentencesSentence(from: Pair<SentenceOfSentences, SentenceOfSentences>): Int {
        val first = all.sentences.inSentencesSentence(from.first)
        val second = all.sentences.inSentencesSentence(from.second)
        FlatPairOfInSentencesSentenceAndInSentencesSentence.startPairOfInSentencesSentenceAndInSentencesSentence(to)
        FlatPairOfInSentencesSentenceAndInSentencesSentence.addFirst(to, first)
        FlatPairOfInSentencesSentenceAndInSentencesSentence.addSecond(to, second)
        return FlatPairOfInSentencesSentenceAndInSentencesSentence.endPairOfInSentencesSentenceAndInSentencesSentence(to)
    }

    private fun pairOfInSentencesSentenceAndListNamed14InOrder(from: Pair<SentenceOfSentences, List<SentenceOfSentences>>): Int {
        val first = all.sentences.inSentencesSentence(from.first)
        val second = places(from.second) { all.sentences.inSentencesSentence(it) }
        FlatPairOfInSentencesSentenceAndListNamed14InOrder.startPairOfInSentencesSentenceAndListNamed14InOrder(to)
        FlatPairOfInSentencesSentenceAndListNamed14InOrder.addFirst(to, first)
        FlatPairOfInSentencesSentenceAndListNamed14InOrder.addSecond(to, second)
        return FlatPairOfInSentencesSentenceAndListNamed14InOrder.endPairOfInSentencesSentenceAndListNamed14InOrder(to)
    }

    private fun pairOfListNamed582InOrderAndListNamed582InOrder(from: Pair<List<SettingValueOfApprovalwords>, List<SettingValueOfApprovalwords>>): Int {
        val first = places(from.first) { inApprovalwordsSettingValue(it) }
        val second = places(from.second) { inApprovalwordsSettingValue(it) }
        FlatPairOfListNamed582InOrderAndListNamed582InOrder.startPairOfListNamed582InOrderAndListNamed582InOrder(to)
        FlatPairOfListNamed582InOrderAndListNamed582InOrder.addFirst(to, first)
        FlatPairOfListNamed582InOrderAndListNamed582InOrder.addSecond(to, second)
        return FlatPairOfListNamed582InOrderAndListNamed582InOrder.endPairOfListNamed582InOrderAndListNamed582InOrder(to)
    }
}
