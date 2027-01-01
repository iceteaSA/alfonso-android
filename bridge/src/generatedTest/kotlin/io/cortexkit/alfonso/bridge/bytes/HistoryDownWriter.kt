// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.causes.Paragraph as ParagraphOfCauses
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
import io.cortexkit.alfonso.bridge.flat.PairOfTextAndMaybeListNamed215InOrder as FlatPairOfTextAndMaybeListNamed215InOrder
import io.cortexkit.alfonso.bridge.history.Answer as AnswerOfHistory
import io.cortexkit.alfonso.bridge.history.By as ByOfHistory
import io.cortexkit.alfonso.bridge.history.Choices as ChoicesOfHistory
import io.cortexkit.alfonso.bridge.history.Deleting as DeletingOfHistory
import io.cortexkit.alfonso.bridge.history.Deletion as DeletionOfHistory
import io.cortexkit.alfonso.bridge.history.Detail as DetailOfHistory
import io.cortexkit.alfonso.bridge.history.Device as DeviceOfHistory
import io.cortexkit.alfonso.bridge.history.EntryWording as EntryWordingOfHistory
import io.cortexkit.alfonso.bridge.history.Given as GivenOfHistory
import io.cortexkit.alfonso.bridge.history.Missing as MissingOfHistory
import io.cortexkit.alfonso.bridge.history.Named as NamedOfHistory
import io.cortexkit.alfonso.bridge.history.Note as NoteOfHistory
import io.cortexkit.alfonso.bridge.history.Page as PageOfHistory
import io.cortexkit.alfonso.bridge.history.Question as QuestionOfHistory
import io.cortexkit.alfonso.bridge.history.Row as RowOfHistory
import io.cortexkit.alfonso.bridge.history.What as WhatOfHistory
import io.cortexkit.alfonso.bridge.history.Who as WhoOfHistory

/** Each function puts one value into the buffer and returns its place there. */
internal class HistoryDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inHistoryPage(from: PageOfHistory): Int {
        val rows = places(from.rows) { inHistoryRow(it) }
        val choices = inHistoryChoices(from.choices)
        val fonsos = places(from.fonsos) { inHistoryNamed(it) }
        val notes = places(from.notes) { inHistoryNote(it) }
        val canDelete = places(from.canDelete) { all.permissions.inPermissionsComputerName(it) }
        val deletions = places(from.deletions) { inHistoryDeletion(it) }
        FlatInHistoryPage.startInHistoryPage(to)
        FlatInHistoryPage.addRows(to, rows)
        FlatInHistoryPage.addChoices(to, choices)
        FlatInHistoryPage.addIsAboutOne(to, from.isAboutOne)
        FlatInHistoryPage.addFonsos(to, fonsos)
        FlatInHistoryPage.addIsReading(to, from.isReading)
        FlatInHistoryPage.addIsRefreshing(to, from.isRefreshing)
        FlatInHistoryPage.addMore(to, from.more.ordinal)
        from.empty?.let { present { FlatInHistoryPage.addEmpty(to, it.ordinal) } }
        FlatInHistoryPage.addNotes(to, notes)
        FlatInHistoryPage.addCanDelete(to, canDelete)
        FlatInHistoryPage.addDeletions(to, deletions)
        return FlatInHistoryPage.endInHistoryPage(to)
    }

    fun inHistoryRow(from: RowOfHistory): Int {
        val key = text(from.key.text)
        val who = inHistoryWho(from.who)
        val forWhom = places(from.forWhom) { inHistoryNamed(it) }
        val what = inHistoryWhat(from.what)
        val asked = from.asked?.let { all.approval.inApprovalCardText(it) } ?: 0
        val given = inHistoryGiven(from.given)
        val by = inHistoryBy(from.by)
        val computer = from.computer?.let { all.permissions.inPermissionsComputerName(it) } ?: 0
        val wording = from.wording?.let { inHistoryEntryWording(it) } ?: 0
        FlatInHistoryRow.startInHistoryRow(to)
        FlatInHistoryRow.addKey(to, key)
        FlatInHistoryRow.addAt(to, from.at)
        FlatInHistoryRow.addWho(to, who)
        FlatInHistoryRow.addForWhom(to, forWhom)
        FlatInHistoryRow.addWhat(to, what)
        FlatInHistoryRow.addAsked(to, asked)
        FlatInHistoryRow.addGiven(to, given)
        FlatInHistoryRow.addBy(to, by)
        FlatInHistoryRow.addComputer(to, computer)
        FlatInHistoryRow.addWording(to, wording)
        return FlatInHistoryRow.endInHistoryRow(to)
    }

    fun inHistoryWho(from: WhoOfHistory): Int = when (from) {
        is WhoOfHistory.Fonso -> {
            val named = inHistoryNamed(from.named)
            FlatInHistoryWho.startInHistoryWho(to)
            FlatInHistoryWho.addVariant(to, FlatInHistoryWhoVariant.Fonso)
            FlatInHistoryWho.addNamed(to, named)
            FlatInHistoryWho.endInHistoryWho(to)
        }
        is WhoOfHistory.Worker -> {
            val of = inHistoryNamed(from.of)
            val title = from.title?.let { all.approval.inApprovalCardText(it) } ?: 0
            FlatInHistoryWho.startInHistoryWho(to)
            FlatInHistoryWho.addVariant(to, FlatInHistoryWhoVariant.Worker)
            FlatInHistoryWho.addOf(to, of)
            FlatInHistoryWho.addTitle(to, title)
            FlatInHistoryWho.endInHistoryWho(to)
        }
        is WhoOfHistory.Other -> {
            val text = all.approval.inApprovalCardText(from.text)
            FlatInHistoryWho.startInHistoryWho(to)
            FlatInHistoryWho.addVariant(to, FlatInHistoryWhoVariant.Other)
            FlatInHistoryWho.addText(to, text)
            FlatInHistoryWho.endInHistoryWho(to)
        }
        is WhoOfHistory.Part -> {
            val partText = text(from.text)
            FlatInHistoryWho.startInHistoryWho(to)
            FlatInHistoryWho.addVariant(to, FlatInHistoryWhoVariant.Part)
            FlatInHistoryWho.addPartText(to, partText)
            FlatInHistoryWho.endInHistoryWho(to)
        }
        WhoOfHistory.NotNamed -> {
            FlatInHistoryWho.startInHistoryWho(to)
            FlatInHistoryWho.addVariant(to, FlatInHistoryWhoVariant.NotNamed)
            FlatInHistoryWho.endInHistoryWho(to)
        }
    }

    fun inHistoryNamed(from: NamedOfHistory): Int {
        val id = text(from.id.text)
        val name = from.name?.let { text(it) } ?: 0
        FlatInHistoryNamed.startInHistoryNamed(to)
        FlatInHistoryNamed.addId(to, id)
        FlatInHistoryNamed.addName(to, name)
        return FlatInHistoryNamed.endInHistoryNamed(to)
    }

    fun inHistoryWhat(from: WhatOfHistory): Int = when (from) {
        is WhatOfHistory.Request -> {
            val kind = all.approval.inApprovalKind(from.kind)
            FlatInHistoryWhat.startInHistoryWhat(to)
            FlatInHistoryWhat.addVariant(to, FlatInHistoryWhatVariant.Request)
            FlatInHistoryWhat.addKind(to, kind)
            FlatInHistoryWhat.endInHistoryWhat(to)
        }
        WhatOfHistory.PermissionGiven -> {
            FlatInHistoryWhat.startInHistoryWhat(to)
            FlatInHistoryWhat.addVariant(to, FlatInHistoryWhatVariant.PermissionGiven)
            FlatInHistoryWhat.endInHistoryWhat(to)
        }
        WhatOfHistory.DenialLifted -> {
            FlatInHistoryWhat.startInHistoryWhat(to)
            FlatInHistoryWhat.addVariant(to, FlatInHistoryWhatVariant.DenialLifted)
            FlatInHistoryWhat.endInHistoryWhat(to)
        }
        WhatOfHistory.PermissionRemoved -> {
            FlatInHistoryWhat.startInHistoryWhat(to)
            FlatInHistoryWhat.addVariant(to, FlatInHistoryWhatVariant.PermissionRemoved)
            FlatInHistoryWhat.endInHistoryWhat(to)
        }
        WhatOfHistory.HistoryDeleted -> {
            FlatInHistoryWhat.startInHistoryWhat(to)
            FlatInHistoryWhat.addVariant(to, FlatInHistoryWhatVariant.HistoryDeleted)
            FlatInHistoryWhat.endInHistoryWhat(to)
        }
    }

    fun inHistoryGiven(from: GivenOfHistory): Int {
        val answer = from.answer?.let { all.approval.inApprovalCardText(it) } ?: 0
        FlatInHistoryGiven.startInHistoryGiven(to)
        FlatInHistoryGiven.addEffect(to, from.effect.ordinal)
        FlatInHistoryGiven.addAnswer(to, answer)
        return FlatInHistoryGiven.endInHistoryGiven(to)
    }

    fun inHistoryBy(from: ByOfHistory): Int = when (from) {
        is ByOfHistory.You -> {
            val device = inHistoryDevice(from.device)
            FlatInHistoryBy.startInHistoryBy(to)
            FlatInHistoryBy.addVariant(to, FlatInHistoryByVariant.You)
            FlatInHistoryBy.addDevice(to, device)
            FlatInHistoryBy.endInHistoryBy(to)
        }
        is ByOfHistory.Fonso -> {
            val named = inHistoryNamed(from.named)
            FlatInHistoryBy.startInHistoryBy(to)
            FlatInHistoryBy.addVariant(to, FlatInHistoryByVariant.Fonso)
            FlatInHistoryBy.addNamed(to, named)
            FlatInHistoryBy.endInHistoryBy(to)
        }
        ByOfHistory.NotKnown -> {
            FlatInHistoryBy.startInHistoryBy(to)
            FlatInHistoryBy.addVariant(to, FlatInHistoryByVariant.NotKnown)
            FlatInHistoryBy.endInHistoryBy(to)
        }
    }

    fun inHistoryDevice(from: DeviceOfHistory): Int = when (from) {
        DeviceOfHistory.ThisPhone -> {
            FlatInHistoryDevice.startInHistoryDevice(to)
            FlatInHistoryDevice.addVariant(to, FlatInHistoryDeviceVariant.ThisPhone)
            FlatInHistoryDevice.endInHistoryDevice(to)
        }
        is DeviceOfHistory.Other -> {
            val name = text(from.name)
            FlatInHistoryDevice.startInHistoryDevice(to)
            FlatInHistoryDevice.addVariant(to, FlatInHistoryDeviceVariant.Other)
            FlatInHistoryDevice.addName(to, name)
            FlatInHistoryDevice.addKind(to, from.kind.ordinal)
            FlatInHistoryDevice.endInHistoryDevice(to)
        }
        is DeviceOfHistory.AlfonsoOn -> {
            val text = text(from.text)
            FlatInHistoryDevice.startInHistoryDevice(to)
            FlatInHistoryDevice.addVariant(to, FlatInHistoryDeviceVariant.AlfonsoOn)
            FlatInHistoryDevice.addText(to, text)
            FlatInHistoryDevice.endInHistoryDevice(to)
        }
        is DeviceOfHistory.NoLongerPaired -> {
            val noLongerPairedName = from.name?.let { text(it) } ?: 0
            FlatInHistoryDevice.startInHistoryDevice(to)
            FlatInHistoryDevice.addVariant(to, FlatInHistoryDeviceVariant.NoLongerPaired)
            FlatInHistoryDevice.addNoLongerPairedName(to, noLongerPairedName)
            FlatInHistoryDevice.addKind(to, from.kind.ordinal)
            FlatInHistoryDevice.endInHistoryDevice(to)
        }
        DeviceOfHistory.NotKnown -> {
            FlatInHistoryDevice.startInHistoryDevice(to)
            FlatInHistoryDevice.addVariant(to, FlatInHistoryDeviceVariant.NotKnown)
            FlatInHistoryDevice.endInHistoryDevice(to)
        }
    }

    fun inHistoryEntryWording(from: EntryWordingOfHistory): Int {
        val language = text(from.language)
        val texts = places(from.texts) { pairOfTextAndMaybeListNamed215InOrder(it) }
        FlatInHistoryEntryWording.startInHistoryEntryWording(to)
        FlatInHistoryEntryWording.addLanguage(to, language)
        FlatInHistoryEntryWording.addTexts(to, texts)
        return FlatInHistoryEntryWording.endInHistoryEntryWording(to)
    }

    fun inHistoryChoices(from: ChoicesOfHistory): Int {
        val fonso = from.fonso?.let { text(it.text) } ?: 0
        FlatInHistoryChoices.startInHistoryChoices(to)
        FlatInHistoryChoices.addBy(to, from.by.ordinal)
        FlatInHistoryChoices.addFonso(to, fonso)
        return FlatInHistoryChoices.endInHistoryChoices(to)
    }

    fun inHistoryNote(from: NoteOfHistory): Int {
        val computer = all.permissions.inPermissionsComputerName(from.computer)
        val why = inHistoryMissing(from.why)
        FlatInHistoryNote.startInHistoryNote(to)
        FlatInHistoryNote.addComputer(to, computer)
        FlatInHistoryNote.addWhy(to, why)
        from.downTo?.let { present { FlatInHistoryNote.addDownTo(to, it) } }
        return FlatInHistoryNote.endInHistoryNote(to)
    }

    fun inHistoryMissing(from: MissingOfHistory): Int = when (from) {
        MissingOfHistory.Unreached -> {
            FlatInHistoryMissing.startInHistoryMissing(to)
            FlatInHistoryMissing.addVariant(to, FlatInHistoryMissingVariant.Unreached)
            FlatInHistoryMissing.endInHistoryMissing(to)
        }
        MissingOfHistory.NeedsUpdate -> {
            FlatInHistoryMissing.startInHistoryMissing(to)
            FlatInHistoryMissing.addVariant(to, FlatInHistoryMissingVariant.NeedsUpdate)
            FlatInHistoryMissing.endInHistoryMissing(to)
        }
        is MissingOfHistory.Refused -> {
            val code = from.code?.let { text(it) } ?: 0
            FlatInHistoryMissing.startInHistoryMissing(to)
            FlatInHistoryMissing.addVariant(to, FlatInHistoryMissingVariant.Refused)
            FlatInHistoryMissing.addCode(to, code)
            FlatInHistoryMissing.endInHistoryMissing(to)
        }
        MissingOfHistory.Unreadable -> {
            FlatInHistoryMissing.startInHistoryMissing(to)
            FlatInHistoryMissing.addVariant(to, FlatInHistoryMissingVariant.Unreadable)
            FlatInHistoryMissing.endInHistoryMissing(to)
        }
        MissingOfHistory.Reading -> {
            FlatInHistoryMissing.startInHistoryMissing(to)
            FlatInHistoryMissing.addVariant(to, FlatInHistoryMissingVariant.Reading)
            FlatInHistoryMissing.endInHistoryMissing(to)
        }
        is MissingOfHistory.Entries -> {
            FlatInHistoryMissing.startInHistoryMissing(to)
            FlatInHistoryMissing.addVariant(to, FlatInHistoryMissingVariant.Entries)
            FlatInHistoryMissing.addNumber(to, from.number)
            FlatInHistoryMissing.endInHistoryMissing(to)
        }
    }

    fun inHistoryDeletion(from: DeletionOfHistory): Int {
        val computer = all.permissions.inPermissionsComputerName(from.computer)
        val state = inHistoryDeleting(from.state)
        FlatInHistoryDeletion.startInHistoryDeletion(to)
        FlatInHistoryDeletion.addComputer(to, computer)
        FlatInHistoryDeletion.addState(to, state)
        FlatInHistoryDeletion.addIsOver(to, from.isOver)
        return FlatInHistoryDeletion.endInHistoryDeletion(to)
    }

    fun inHistoryDeleting(from: DeletingOfHistory): Int = when (from) {
        DeletingOfHistory.Verifying -> {
            FlatInHistoryDeleting.startInHistoryDeleting(to)
            FlatInHistoryDeleting.addVariant(to, FlatInHistoryDeletingVariant.Verifying)
            FlatInHistoryDeleting.endInHistoryDeleting(to)
        }
        DeletingOfHistory.Sending -> {
            FlatInHistoryDeleting.startInHistoryDeleting(to)
            FlatInHistoryDeleting.addVariant(to, FlatInHistoryDeletingVariant.Sending)
            FlatInHistoryDeleting.endInHistoryDeleting(to)
        }
        DeletingOfHistory.Checking -> {
            FlatInHistoryDeleting.startInHistoryDeleting(to)
            FlatInHistoryDeleting.addVariant(to, FlatInHistoryDeletingVariant.Checking)
            FlatInHistoryDeleting.endInHistoryDeleting(to)
        }
        DeletingOfHistory.Done -> {
            FlatInHistoryDeleting.startInHistoryDeleting(to)
            FlatInHistoryDeleting.addVariant(to, FlatInHistoryDeletingVariant.Done)
            FlatInHistoryDeleting.endInHistoryDeleting(to)
        }
        DeletingOfHistory.NotVerified -> {
            FlatInHistoryDeleting.startInHistoryDeleting(to)
            FlatInHistoryDeleting.addVariant(to, FlatInHistoryDeletingVariant.NotVerified)
            FlatInHistoryDeleting.endInHistoryDeleting(to)
        }
        is DeletingOfHistory.NoCheck -> {
            FlatInHistoryDeleting.startInHistoryDeleting(to)
            FlatInHistoryDeleting.addVariant(to, FlatInHistoryDeletingVariant.NoCheck)
            FlatInHistoryDeleting.addWhy(to, from.why.ordinal)
            FlatInHistoryDeleting.endInHistoryDeleting(to)
        }
        DeletingOfHistory.NotReached -> {
            FlatInHistoryDeleting.startInHistoryDeleting(to)
            FlatInHistoryDeleting.addVariant(to, FlatInHistoryDeletingVariant.NotReached)
            FlatInHistoryDeleting.endInHistoryDeleting(to)
        }
        DeletingOfHistory.StillThere -> {
            FlatInHistoryDeleting.startInHistoryDeleting(to)
            FlatInHistoryDeleting.addVariant(to, FlatInHistoryDeletingVariant.StillThere)
            FlatInHistoryDeleting.endInHistoryDeleting(to)
        }
        DeletingOfHistory.NotKnown -> {
            FlatInHistoryDeleting.startInHistoryDeleting(to)
            FlatInHistoryDeleting.addVariant(to, FlatInHistoryDeletingVariant.NotKnown)
            FlatInHistoryDeleting.endInHistoryDeleting(to)
        }
        is DeletingOfHistory.Refused -> {
            val code = from.code?.let { text(it) } ?: 0
            FlatInHistoryDeleting.startInHistoryDeleting(to)
            FlatInHistoryDeleting.addVariant(to, FlatInHistoryDeletingVariant.Refused)
            FlatInHistoryDeleting.addCode(to, code)
            FlatInHistoryDeleting.endInHistoryDeleting(to)
        }
    }

    fun inHistoryAnswer(from: AnswerOfHistory): Int {
        val key = text(from.key.text)
        val computer = all.permissions.inPermissionsComputerName(from.computer)
        val who = inHistoryWho(from.who)
        val forWhom = places(from.forWhom) { inHistoryNamed(it) }
        val what = inHistoryWhat(from.what)
        val summary = from.summary?.let { all.approval.inApprovalCardText(it) } ?: 0
        val title = from.title?.let { all.approval.inApprovalCardText(it) } ?: 0
        val prompt = places(from.prompt) { all.approval.inApprovalParagraph(it) }
        val target = from.target?.let { all.approval.inApprovalTarget(it) } ?: 0
        val facts = places(from.facts) { inHistoryDetail(it) }
        val details = places(from.details) { inHistoryDetail(it) }
        val refused = places(from.refused) { inHistoryDetail(it) }
        val picked = places(from.picked) { all.approval.inApprovalCardText(it) }
        val given = inHistoryGiven(from.given)
        val by = inHistoryBy(from.by)
        val permissionsOf = places(from.permissionsOf) { inHistoryNamed(it) }
        val wording = from.wording?.let { inHistoryEntryWording(it) } ?: 0
        FlatInHistoryAnswer.startInHistoryAnswer(to)
        FlatInHistoryAnswer.addKey(to, key)
        FlatInHistoryAnswer.addAt(to, from.at)
        FlatInHistoryAnswer.addComputer(to, computer)
        FlatInHistoryAnswer.addWho(to, who)
        FlatInHistoryAnswer.addForWhom(to, forWhom)
        FlatInHistoryAnswer.addWhat(to, what)
        FlatInHistoryAnswer.addSummary(to, summary)
        FlatInHistoryAnswer.addTitle(to, title)
        FlatInHistoryAnswer.addPrompt(to, prompt)
        FlatInHistoryAnswer.addTarget(to, target)
        FlatInHistoryAnswer.addFacts(to, facts)
        FlatInHistoryAnswer.addDetails(to, details)
        FlatInHistoryAnswer.addRefused(to, refused)
        FlatInHistoryAnswer.addPicked(to, picked)
        FlatInHistoryAnswer.addGiven(to, given)
        FlatInHistoryAnswer.addBy(to, by)
        FlatInHistoryAnswer.addIsVerified(to, from.isVerified)
        FlatInHistoryAnswer.addIsShortened(to, from.isShortened)
        FlatInHistoryAnswer.addIsIncomplete(to, from.isIncomplete)
        FlatInHistoryAnswer.addPermissionsOf(to, permissionsOf)
        FlatInHistoryAnswer.addWording(to, wording)
        return FlatInHistoryAnswer.endInHistoryAnswer(to)
    }

    fun inHistoryDetail(from: DetailOfHistory): Int {
        val label = from.label?.let { all.approval.inApprovalCardText(it) } ?: 0
        val text = places(from.text) { all.approval.inApprovalParagraph(it) }
        FlatInHistoryDetail.startInHistoryDetail(to)
        FlatInHistoryDetail.addLabel(to, label)
        FlatInHistoryDetail.addText(to, text)
        FlatInHistoryDetail.addIsCommand(to, from.isCommand)
        return FlatInHistoryDetail.endInHistoryDetail(to)
    }

    fun inHistoryQuestion(from: QuestionOfHistory): Int {
        val computer = all.permissions.inPermissionsComputerName(from.computer)
        FlatInHistoryQuestion.startInHistoryQuestion(to)
        FlatInHistoryQuestion.addId(to, from.id.number)
        FlatInHistoryQuestion.addComputer(to, computer)
        return FlatInHistoryQuestion.endInHistoryQuestion(to)
    }

    private fun pairOfTextAndMaybeListNamed215InOrder(from: Pair<String, List<ParagraphOfCauses>?>): Int {
        val first = text(from.first)
        val second = from.second?.let { places(it, evenIfEmpty = true) { all.causes.inCausesParagraph(it) } } ?: 0
        FlatPairOfTextAndMaybeListNamed215InOrder.startPairOfTextAndMaybeListNamed215InOrder(to)
        FlatPairOfTextAndMaybeListNamed215InOrder.addFirst(to, first)
        FlatPairOfTextAndMaybeListNamed215InOrder.addSecond(to, second)
        return FlatPairOfTextAndMaybeListNamed215InOrder.endPairOfTextAndMaybeListNamed215InOrder(to)
    }
}
