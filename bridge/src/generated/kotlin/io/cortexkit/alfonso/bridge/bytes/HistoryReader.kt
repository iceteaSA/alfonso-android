// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.flat.InApprovalCardText as FlatInApprovalCardText
import io.cortexkit.alfonso.bridge.flat.InApprovalKind as FlatInApprovalKind
import io.cortexkit.alfonso.bridge.flat.InApprovalParagraph as FlatInApprovalParagraph
import io.cortexkit.alfonso.bridge.flat.InApprovalTarget as FlatInApprovalTarget
import io.cortexkit.alfonso.bridge.flat.InCausesParagraph as FlatInCausesParagraph
import io.cortexkit.alfonso.bridge.flat.InHistoryAnswer as FlatInHistoryAnswer
import io.cortexkit.alfonso.bridge.flat.InHistoryBy as FlatInHistoryBy
import io.cortexkit.alfonso.bridge.flat.InHistoryByVariant as FlatInHistoryByVariant
import io.cortexkit.alfonso.bridge.flat.InHistoryChoices as FlatInHistoryChoices
import io.cortexkit.alfonso.bridge.flat.InHistoryDeleting as FlatInHistoryDeleting
import io.cortexkit.alfonso.bridge.flat.InHistoryDeletingVariant as FlatInHistoryDeletingVariant
import io.cortexkit.alfonso.bridge.flat.InHistoryDeletion as FlatInHistoryDeletion
import io.cortexkit.alfonso.bridge.flat.InHistoryDetail as FlatInHistoryDetail
import io.cortexkit.alfonso.bridge.flat.InHistoryDevice as FlatInHistoryDevice
import io.cortexkit.alfonso.bridge.flat.InHistoryDeviceVariant as FlatInHistoryDeviceVariant
import io.cortexkit.alfonso.bridge.flat.InHistoryEntryWording as FlatInHistoryEntryWording
import io.cortexkit.alfonso.bridge.flat.InHistoryGiven as FlatInHistoryGiven
import io.cortexkit.alfonso.bridge.flat.InHistoryMissing as FlatInHistoryMissing
import io.cortexkit.alfonso.bridge.flat.InHistoryMissingVariant as FlatInHistoryMissingVariant
import io.cortexkit.alfonso.bridge.flat.InHistoryNamed as FlatInHistoryNamed
import io.cortexkit.alfonso.bridge.flat.InHistoryNote as FlatInHistoryNote
import io.cortexkit.alfonso.bridge.flat.InHistoryPage as FlatInHistoryPage
import io.cortexkit.alfonso.bridge.flat.InHistoryQuestion as FlatInHistoryQuestion
import io.cortexkit.alfonso.bridge.flat.InHistoryRow as FlatInHistoryRow
import io.cortexkit.alfonso.bridge.flat.InHistoryWhat as FlatInHistoryWhat
import io.cortexkit.alfonso.bridge.flat.InHistoryWhatVariant as FlatInHistoryWhatVariant
import io.cortexkit.alfonso.bridge.flat.InHistoryWho as FlatInHistoryWho
import io.cortexkit.alfonso.bridge.flat.InHistoryWhoVariant as FlatInHistoryWhoVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsComputerName as FlatInPermissionsComputerName
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndMaybeListNamed215InOrder as FlatPairOfTextAndMaybeListNamed215InOrder
import io.cortexkit.alfonso.bridge.history.Answer as AnswerOfHistory
import io.cortexkit.alfonso.bridge.history.By as ByOfHistory
import io.cortexkit.alfonso.bridge.history.Choices as ChoicesOfHistory
import io.cortexkit.alfonso.bridge.history.Deleting as DeletingOfHistory
import io.cortexkit.alfonso.bridge.history.Deletion as DeletionOfHistory
import io.cortexkit.alfonso.bridge.history.Detail as DetailOfHistory
import io.cortexkit.alfonso.bridge.history.Device as DeviceOfHistory
import io.cortexkit.alfonso.bridge.history.DeviceKind as DeviceKindOfHistory
import io.cortexkit.alfonso.bridge.history.Effect as EffectOfHistory
import io.cortexkit.alfonso.bridge.history.Empty as EmptyOfHistory
import io.cortexkit.alfonso.bridge.history.EntryWording as EntryWordingOfHistory
import io.cortexkit.alfonso.bridge.history.Given as GivenOfHistory
import io.cortexkit.alfonso.bridge.history.Missing as MissingOfHistory
import io.cortexkit.alfonso.bridge.history.More as MoreOfHistory
import io.cortexkit.alfonso.bridge.history.Named as NamedOfHistory
import io.cortexkit.alfonso.bridge.history.Note as NoteOfHistory
import io.cortexkit.alfonso.bridge.history.Page as PageOfHistory
import io.cortexkit.alfonso.bridge.history.Question as QuestionOfHistory
import io.cortexkit.alfonso.bridge.history.QuestionId as QuestionIdOfHistory
import io.cortexkit.alfonso.bridge.history.Row as RowOfHistory
import io.cortexkit.alfonso.bridge.history.What as WhatOfHistory
import io.cortexkit.alfonso.bridge.history.Who as WhoOfHistory
import io.cortexkit.alfonso.bridge.history.Whose as WhoseOfHistory
import io.cortexkit.alfonso.bridge.permissions.RowKey as RowKeyOfPermissions

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class HistoryReader(private val all: DownReader) {
    private val inHistoryAnswerBy = FlatInHistoryBy()
    private val inHistoryAnswerComputer = FlatInPermissionsComputerName()
    private val inHistoryAnswerDetails = FlatInHistoryDetail()
    private val inHistoryAnswerFacts = FlatInHistoryDetail()
    private val inHistoryAnswerForWhom = FlatInHistoryNamed()
    private val inHistoryAnswerGiven = FlatInHistoryGiven()
    private val inHistoryAnswerPermissionsOf = FlatInHistoryNamed()
    private val inHistoryAnswerPicked = FlatInApprovalCardText()
    private val inHistoryAnswerPrompt = FlatInApprovalParagraph()
    private val inHistoryAnswerRefused = FlatInHistoryDetail()
    private val inHistoryAnswerSummary = FlatInApprovalCardText()
    private val inHistoryAnswerTarget = FlatInApprovalTarget()
    private val inHistoryAnswerTitle = FlatInApprovalCardText()
    private val inHistoryAnswerWhat = FlatInHistoryWhat()
    private val inHistoryAnswerWho = FlatInHistoryWho()
    private val inHistoryAnswerWording = FlatInHistoryEntryWording()
    private val inHistoryByFonsoNamed = FlatInHistoryNamed()
    private val inHistoryByYouDevice = FlatInHistoryDevice()
    private val inHistoryDeletionComputer = FlatInPermissionsComputerName()
    private val inHistoryDeletionState = FlatInHistoryDeleting()
    private val inHistoryDetailLabel = FlatInApprovalCardText()
    private val inHistoryDetailText = FlatInApprovalParagraph()
    private val inHistoryEntryWordingTexts = FlatPairOfTextAndMaybeListNamed215InOrder()
    private val inHistoryGivenAnswer = FlatInApprovalCardText()
    private val inHistoryNoteComputer = FlatInPermissionsComputerName()
    private val inHistoryNoteWhy = FlatInHistoryMissing()
    private val inHistoryPageCanDelete = FlatInPermissionsComputerName()
    private val inHistoryPageChoices = FlatInHistoryChoices()
    private val inHistoryPageDeletions = FlatInHistoryDeletion()
    private val inHistoryPageFonsos = FlatInHistoryNamed()
    private val inHistoryPageNotes = FlatInHistoryNote()
    private val inHistoryPageRows = FlatInHistoryRow()
    private val inHistoryQuestionComputer = FlatInPermissionsComputerName()
    private val inHistoryRowAsked = FlatInApprovalCardText()
    private val inHistoryRowBy = FlatInHistoryBy()
    private val inHistoryRowComputer = FlatInPermissionsComputerName()
    private val inHistoryRowForWhom = FlatInHistoryNamed()
    private val inHistoryRowGiven = FlatInHistoryGiven()
    private val inHistoryRowWhat = FlatInHistoryWhat()
    private val inHistoryRowWho = FlatInHistoryWho()
    private val inHistoryRowWording = FlatInHistoryEntryWording()
    private val inHistoryWhatRequestKind = FlatInApprovalKind()
    private val inHistoryWhoFonsoNamed = FlatInHistoryNamed()
    private val inHistoryWhoOtherText = FlatInApprovalCardText()
    private val inHistoryWhoWorkerOf = FlatInHistoryNamed()
    private val inHistoryWhoWorkerTitle = FlatInApprovalCardText()
    private val pairOfTextAndMaybeListNamed215InOrderSecond = FlatInCausesParagraph()

    fun inHistoryPage(from: FlatInHistoryPage, last: PageOfHistory? = null): PageOfHistory = PageOfHistory(
        rows = if (from.rowsSame()) before(last).rows else list(from.rowsLength()) { inHistoryRow(from.rows(inHistoryPageRows, it)) },
        choices = inHistoryChoices(from.choices(inHistoryPageChoices)),
        isAboutOne = from.isAboutOne(),
        fonsos = if (from.fonsosSame()) before(last).fonsos else list(from.fonsosLength()) { inHistoryNamed(from.fonsos(inHistoryPageFonsos, it)) },
        isReading = from.isReading(),
        isRefreshing = from.isRefreshing(),
        more = inHistoryMore(from.more()),
        empty = if (from.hasEmpty()) inHistoryEmpty(from.empty()) else null,
        notes = list(from.notesLength()) { inHistoryNote(from.notes(inHistoryPageNotes, it)) },
        canDelete = list(from.canDeleteLength()) { all.permissions.inPermissionsComputerName(from.canDelete(inHistoryPageCanDelete, it)) },
        deletions = list(from.deletionsLength()) { inHistoryDeletion(from.deletions(inHistoryPageDeletions, it)) },
    )

    fun inHistoryRow(from: FlatInHistoryRow): RowOfHistory = RowOfHistory(
        key = RowKeyOfPermissions(from.key()),
        at = from.at(),
        who = inHistoryWho(from.who(inHistoryRowWho)),
        forWhom = list(from.forWhomLength()) { inHistoryNamed(from.forWhom(inHistoryRowForWhom, it)) },
        what = inHistoryWhat(from.what(inHistoryRowWhat)),
        asked = from.asked(inHistoryRowAsked)?.let { all.approval.inApprovalCardText(it) },
        given = inHistoryGiven(from.given(inHistoryRowGiven)),
        by = inHistoryBy(from.by(inHistoryRowBy)),
        computer = from.computer(inHistoryRowComputer)?.let { all.permissions.inPermissionsComputerName(it) },
        wording = from.wording(inHistoryRowWording)?.let { inHistoryEntryWording(it) },
    )

    fun inHistoryWho(from: FlatInHistoryWho): WhoOfHistory = when (val variant = from.variant()) {
        FlatInHistoryWhoVariant.Fonso -> WhoOfHistory.Fonso(named = inHistoryNamed(from.named(inHistoryWhoFonsoNamed)))
        FlatInHistoryWhoVariant.Worker -> WhoOfHistory.Worker(
            of = inHistoryNamed(from.of(inHistoryWhoWorkerOf)),
            title = from.title(inHistoryWhoWorkerTitle)?.let { all.approval.inApprovalCardText(it) },
        )
        FlatInHistoryWhoVariant.Other -> WhoOfHistory.Other(
            text = all.approval.inApprovalCardText(from.text(inHistoryWhoOtherText)),
        )
        FlatInHistoryWhoVariant.Part -> WhoOfHistory.Part(text = from.partText())
        FlatInHistoryWhoVariant.NotNamed -> WhoOfHistory.NotNamed
        else -> throw BadBytes("WhoOfHistory $variant")
    }

    fun inHistoryNamed(from: FlatInHistoryNamed): NamedOfHistory = NamedOfHistory(
        id = FonsoId(from.id()),
        name = from.name(),
    )

    fun inHistoryWhat(from: FlatInHistoryWhat): WhatOfHistory = when (val variant = from.variant()) {
        FlatInHistoryWhatVariant.Request -> WhatOfHistory.Request(
            kind = all.approval.inApprovalKind(from.kind(inHistoryWhatRequestKind)),
        )
        FlatInHistoryWhatVariant.PermissionGiven -> WhatOfHistory.PermissionGiven
        FlatInHistoryWhatVariant.DenialLifted -> WhatOfHistory.DenialLifted
        FlatInHistoryWhatVariant.PermissionRemoved -> WhatOfHistory.PermissionRemoved
        FlatInHistoryWhatVariant.HistoryDeleted -> WhatOfHistory.HistoryDeleted
        else -> throw BadBytes("WhatOfHistory $variant")
    }

    fun inHistoryGiven(from: FlatInHistoryGiven): GivenOfHistory = GivenOfHistory(
        effect = inHistoryEffect(from.effect()),
        answer = from.answer(inHistoryGivenAnswer)?.let { all.approval.inApprovalCardText(it) },
    )

    fun inHistoryEffect(number: Int): EffectOfHistory = EffectOfHistory.entries[number]

    fun inHistoryBy(from: FlatInHistoryBy): ByOfHistory = when (val variant = from.variant()) {
        FlatInHistoryByVariant.You -> ByOfHistory.You(device = inHistoryDevice(from.device(inHistoryByYouDevice)))
        FlatInHistoryByVariant.Fonso -> ByOfHistory.Fonso(named = inHistoryNamed(from.named(inHistoryByFonsoNamed)))
        FlatInHistoryByVariant.NotKnown -> ByOfHistory.NotKnown
        else -> throw BadBytes("ByOfHistory $variant")
    }

    fun inHistoryDevice(from: FlatInHistoryDevice): DeviceOfHistory = when (val variant = from.variant()) {
        FlatInHistoryDeviceVariant.ThisPhone -> DeviceOfHistory.ThisPhone
        FlatInHistoryDeviceVariant.Other -> DeviceOfHistory.Other(name = from.name(), kind = inHistoryDeviceKind(from.kind()))
        FlatInHistoryDeviceVariant.AlfonsoOn -> DeviceOfHistory.AlfonsoOn(text = from.text())
        FlatInHistoryDeviceVariant.NoLongerPaired -> DeviceOfHistory.NoLongerPaired(
            name = from.noLongerPairedName(),
            kind = inHistoryDeviceKind(from.kind()),
        )
        FlatInHistoryDeviceVariant.NotKnown -> DeviceOfHistory.NotKnown
        else -> throw BadBytes("DeviceOfHistory $variant")
    }

    fun inHistoryDeviceKind(number: Int): DeviceKindOfHistory = DeviceKindOfHistory.entries[number]

    fun inHistoryEntryWording(from: FlatInHistoryEntryWording): EntryWordingOfHistory = EntryWordingOfHistory(
        language = from.language(),
        texts = list(from.textsLength()) { pairOfTextAndMaybeListNamed215InOrder(from.texts(inHistoryEntryWordingTexts, it)) },
    )

    fun inHistoryChoices(from: FlatInHistoryChoices): ChoicesOfHistory = ChoicesOfHistory(
        by = inHistoryWhose(from.by()),
        fonso = from.fonso()?.let { FonsoId(it) },
    )

    fun inHistoryWhose(number: Int): WhoseOfHistory = WhoseOfHistory.entries[number]

    fun inHistoryMore(number: Int): MoreOfHistory = MoreOfHistory.entries[number]

    fun inHistoryEmpty(number: Int): EmptyOfHistory = EmptyOfHistory.entries[number]

    fun inHistoryNote(from: FlatInHistoryNote): NoteOfHistory = NoteOfHistory(
        computer = all.permissions.inPermissionsComputerName(from.computer(inHistoryNoteComputer)),
        why = inHistoryMissing(from.why(inHistoryNoteWhy)),
        downTo = if (from.hasDownTo()) from.downTo() else null,
    )

    fun inHistoryMissing(from: FlatInHistoryMissing): MissingOfHistory = when (val variant = from.variant()) {
        FlatInHistoryMissingVariant.Unreached -> MissingOfHistory.Unreached
        FlatInHistoryMissingVariant.NeedsUpdate -> MissingOfHistory.NeedsUpdate
        FlatInHistoryMissingVariant.Refused -> MissingOfHistory.Refused(code = from.code())
        FlatInHistoryMissingVariant.Unreadable -> MissingOfHistory.Unreadable
        FlatInHistoryMissingVariant.Reading -> MissingOfHistory.Reading
        FlatInHistoryMissingVariant.Entries -> MissingOfHistory.Entries(number = from.number())
        else -> throw BadBytes("MissingOfHistory $variant")
    }

    fun inHistoryDeletion(from: FlatInHistoryDeletion): DeletionOfHistory = DeletionOfHistory(
        computer = all.permissions.inPermissionsComputerName(from.computer(inHistoryDeletionComputer)),
        state = inHistoryDeleting(from.state(inHistoryDeletionState)),
        isOver = from.isOver(),
    )

    fun inHistoryDeleting(from: FlatInHistoryDeleting): DeletingOfHistory = when (val variant = from.variant()) {
        FlatInHistoryDeletingVariant.Verifying -> DeletingOfHistory.Verifying
        FlatInHistoryDeletingVariant.Sending -> DeletingOfHistory.Sending
        FlatInHistoryDeletingVariant.Checking -> DeletingOfHistory.Checking
        FlatInHistoryDeletingVariant.Done -> DeletingOfHistory.Done
        FlatInHistoryDeletingVariant.NotVerified -> DeletingOfHistory.NotVerified
        FlatInHistoryDeletingVariant.NoCheck -> DeletingOfHistory.NoCheck(why = all.approval.inApprovalNoCheck(from.why()))
        FlatInHistoryDeletingVariant.NotReached -> DeletingOfHistory.NotReached
        FlatInHistoryDeletingVariant.StillThere -> DeletingOfHistory.StillThere
        FlatInHistoryDeletingVariant.NotKnown -> DeletingOfHistory.NotKnown
        FlatInHistoryDeletingVariant.Refused -> DeletingOfHistory.Refused(code = from.code())
        else -> throw BadBytes("DeletingOfHistory $variant")
    }

    fun inHistoryAnswer(from: FlatInHistoryAnswer): AnswerOfHistory = AnswerOfHistory(
        key = RowKeyOfPermissions(from.key()),
        at = from.at(),
        computer = all.permissions.inPermissionsComputerName(from.computer(inHistoryAnswerComputer)),
        who = inHistoryWho(from.who(inHistoryAnswerWho)),
        forWhom = list(from.forWhomLength()) { inHistoryNamed(from.forWhom(inHistoryAnswerForWhom, it)) },
        what = inHistoryWhat(from.what(inHistoryAnswerWhat)),
        summary = from.summary(inHistoryAnswerSummary)?.let { all.approval.inApprovalCardText(it) },
        title = from.title(inHistoryAnswerTitle)?.let { all.approval.inApprovalCardText(it) },
        prompt = list(from.promptLength()) { all.approval.inApprovalParagraph(from.prompt(inHistoryAnswerPrompt, it)) },
        target = from.target(inHistoryAnswerTarget)?.let { all.approval.inApprovalTarget(it) },
        facts = list(from.factsLength()) { inHistoryDetail(from.facts(inHistoryAnswerFacts, it)) },
        details = list(from.detailsLength()) { inHistoryDetail(from.details(inHistoryAnswerDetails, it)) },
        refused = list(from.refusedLength()) { inHistoryDetail(from.refused(inHistoryAnswerRefused, it)) },
        picked = list(from.pickedLength()) { all.approval.inApprovalCardText(from.picked(inHistoryAnswerPicked, it)) },
        given = inHistoryGiven(from.given(inHistoryAnswerGiven)),
        by = inHistoryBy(from.by(inHistoryAnswerBy)),
        isVerified = from.isVerified(),
        isShortened = from.isShortened(),
        isIncomplete = from.isIncomplete(),
        permissionsOf = list(from.permissionsOfLength()) { inHistoryNamed(from.permissionsOf(inHistoryAnswerPermissionsOf, it)) },
        wording = from.wording(inHistoryAnswerWording)?.let { inHistoryEntryWording(it) },
    )

    fun inHistoryDetail(from: FlatInHistoryDetail): DetailOfHistory = DetailOfHistory(
        label = from.label(inHistoryDetailLabel)?.let { all.approval.inApprovalCardText(it) },
        text = list(from.textLength()) { all.approval.inApprovalParagraph(from.text(inHistoryDetailText, it)) },
        isCommand = from.isCommand(),
    )

    fun inHistoryQuestion(from: FlatInHistoryQuestion): QuestionOfHistory = QuestionOfHistory(
        id = QuestionIdOfHistory(from.id()),
        computer = all.permissions.inPermissionsComputerName(from.computer(inHistoryQuestionComputer)),
    )

    private fun pairOfTextAndMaybeListNamed215InOrder(from: FlatPairOfTextAndMaybeListNamed215InOrder) = Pair(from.first(), if (from.secondVector() == null) null else list(from.secondLength()) { all.causes.inCausesParagraph(from.second(pairOfTextAndMaybeListNamed215InOrderSecond, it)) })
}
