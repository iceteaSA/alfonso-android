// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InPermissionsAllowedOn as FlatInPermissionsAllowedOn
import io.cortexkit.alfonso.bridge.flat.InPermissionsAsking as FlatInPermissionsAsking
import io.cortexkit.alfonso.bridge.flat.InPermissionsAskingVariant as FlatInPermissionsAskingVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsChoice as FlatInPermissionsChoice
import io.cortexkit.alfonso.bridge.flat.InPermissionsChoiceVariant as FlatInPermissionsChoiceVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsComputerName as FlatInPermissionsComputerName
import io.cortexkit.alfonso.bridge.flat.InPermissionsConfirmAll as FlatInPermissionsConfirmAll
import io.cortexkit.alfonso.bridge.flat.InPermissionsElsewhere as FlatInPermissionsElsewhere
import io.cortexkit.alfonso.bridge.flat.InPermissionsEnds as FlatInPermissionsEnds
import io.cortexkit.alfonso.bridge.flat.InPermissionsFound as FlatInPermissionsFound
import io.cortexkit.alfonso.bridge.flat.InPermissionsHolderKey as FlatInPermissionsHolderKey
import io.cortexkit.alfonso.bridge.flat.InPermissionsHolderKeyVariant as FlatInPermissionsHolderKeyVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsHolderPage as FlatInPermissionsHolderPage
import io.cortexkit.alfonso.bridge.flat.InPermissionsHolderRow as FlatInPermissionsHolderRow
import io.cortexkit.alfonso.bridge.flat.InPermissionsKept as FlatInPermissionsKept
import io.cortexkit.alfonso.bridge.flat.InPermissionsKeptVariant as FlatInPermissionsKeptVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsLeftOut as FlatInPermissionsLeftOut
import io.cortexkit.alfonso.bridge.flat.InPermissionsMail as FlatInPermissionsMail
import io.cortexkit.alfonso.bridge.flat.InPermissionsMailRule as FlatInPermissionsMailRule
import io.cortexkit.alfonso.bridge.flat.InPermissionsMailTo as FlatInPermissionsMailTo
import io.cortexkit.alfonso.bridge.flat.InPermissionsMailToVariant as FlatInPermissionsMailToVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsMailVariant as FlatInPermissionsMailVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsModule as FlatInPermissionsModule
import io.cortexkit.alfonso.bridge.flat.InPermissionsNotRevoked as FlatInPermissionsNotRevoked
import io.cortexkit.alfonso.bridge.flat.InPermissionsNotRevokedVariant as FlatInPermissionsNotRevokedVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsNotSigned as FlatInPermissionsNotSigned
import io.cortexkit.alfonso.bridge.flat.InPermissionsNotSignedVariant as FlatInPermissionsNotSignedVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsNote as FlatInPermissionsNote
import io.cortexkit.alfonso.bridge.flat.InPermissionsNoteVariant as FlatInPermissionsNoteVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsOtherRow as FlatInPermissionsOtherRow
import io.cortexkit.alfonso.bridge.flat.InPermissionsPage as FlatInPermissionsPage
import io.cortexkit.alfonso.bridge.flat.InPermissionsPermissionIdentity as FlatInPermissionsPermissionIdentity
import io.cortexkit.alfonso.bridge.flat.InPermissionsPermissionIdentityVariant as FlatInPermissionsPermissionIdentityVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsPermissionText as FlatInPermissionsPermissionText
import io.cortexkit.alfonso.bridge.flat.InPermissionsPlace as FlatInPermissionsPlace
import io.cortexkit.alfonso.bridge.flat.InPermissionsPlaceState as FlatInPermissionsPlaceState
import io.cortexkit.alfonso.bridge.flat.InPermissionsPlaceStateVariant as FlatInPermissionsPlaceStateVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsQuestion as FlatInPermissionsQuestion
import io.cortexkit.alfonso.bridge.flat.InPermissionsRemovalOn as FlatInPermissionsRemovalOn
import io.cortexkit.alfonso.bridge.flat.InPermissionsRow as FlatInPermissionsRow
import io.cortexkit.alfonso.bridge.flat.InPermissionsSaid as FlatInPermissionsSaid
import io.cortexkit.alfonso.bridge.flat.InPermissionsSeen as FlatInPermissionsSeen
import io.cortexkit.alfonso.bridge.flat.InPermissionsSeenVariant as FlatInPermissionsSeenVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsSheet as FlatInPermissionsSheet
import io.cortexkit.alfonso.bridge.flat.InPermissionsSheetPart as FlatInPermissionsSheetPart
import io.cortexkit.alfonso.bridge.flat.InPermissionsSheetState as FlatInPermissionsSheetState
import io.cortexkit.alfonso.bridge.flat.InPermissionsSheetStateVariant as FlatInPermissionsSheetStateVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsStoppedBy as FlatInPermissionsStoppedBy
import io.cortexkit.alfonso.bridge.flat.InPermissionsStoppedByVariant as FlatInPermissionsStoppedByVariant
import io.cortexkit.alfonso.bridge.flat.InPermissionsWentBackNotice as FlatInPermissionsWentBackNotice
import io.cortexkit.alfonso.bridge.flat.InPermissionsWhichComputer as FlatInPermissionsWhichComputer
import io.cortexkit.alfonso.bridge.flat.InPermissionsWhyLeftOut as FlatInPermissionsWhyLeftOut
import io.cortexkit.alfonso.bridge.flat.InPermissionsWhyLeftOutVariant as FlatInPermissionsWhyLeftOutVariant
import io.cortexkit.alfonso.bridge.permissions.AllowedOn as AllowedOnOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Asking as AskingOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Choice as ChoiceOfPermissions
import io.cortexkit.alfonso.bridge.permissions.ComputerName as ComputerNameOfPermissions
import io.cortexkit.alfonso.bridge.permissions.ConfirmAll as ConfirmAllOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Elsewhere as ElsewhereOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Ends as EndsOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Found as FoundOfPermissions
import io.cortexkit.alfonso.bridge.permissions.HolderKey as HolderKeyOfPermissions
import io.cortexkit.alfonso.bridge.permissions.HolderPage as HolderPageOfPermissions
import io.cortexkit.alfonso.bridge.permissions.HolderRow as HolderRowOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Kept as KeptOfPermissions
import io.cortexkit.alfonso.bridge.permissions.LeftOut as LeftOutOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Mail as MailOfPermissions
import io.cortexkit.alfonso.bridge.permissions.MailRule as MailRuleOfPermissions
import io.cortexkit.alfonso.bridge.permissions.MailTo as MailToOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Module as ModuleOfPermissions
import io.cortexkit.alfonso.bridge.permissions.NotRevoked as NotRevokedOfPermissions
import io.cortexkit.alfonso.bridge.permissions.NotSigned as NotSignedOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Note as NoteOfPermissions
import io.cortexkit.alfonso.bridge.permissions.OtherRow as OtherRowOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Page as PageOfPermissions
import io.cortexkit.alfonso.bridge.permissions.PermissionIdentity as PermissionIdentityOfPermissions
import io.cortexkit.alfonso.bridge.permissions.PermissionText as PermissionTextOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Place as PlaceOfPermissions
import io.cortexkit.alfonso.bridge.permissions.PlaceState as PlaceStateOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Question as QuestionOfPermissions
import io.cortexkit.alfonso.bridge.permissions.RemovalOn as RemovalOnOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Row as RowOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Said as SaidOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Seen as SeenOfPermissions
import io.cortexkit.alfonso.bridge.permissions.Sheet as SheetOfPermissions
import io.cortexkit.alfonso.bridge.permissions.SheetPart as SheetPartOfPermissions
import io.cortexkit.alfonso.bridge.permissions.SheetState as SheetStateOfPermissions
import io.cortexkit.alfonso.bridge.permissions.StoppedBy as StoppedByOfPermissions
import io.cortexkit.alfonso.bridge.permissions.WentBackNotice as WentBackNoticeOfPermissions
import io.cortexkit.alfonso.bridge.permissions.WhichComputer as WhichComputerOfPermissions
import io.cortexkit.alfonso.bridge.permissions.WhyLeftOut as WhyLeftOutOfPermissions

/** Each function puts one value into the buffer and returns its place there. */
internal class PermissionsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inPermissionsPage(from: PageOfPermissions): Int {
        val holders = places(from.holders) { inPermissionsHolderRow(it) }
        val notes = places(from.notes) { inPermissionsNote(it) }
        val said = places(from.said) { inPermissionsSaid(it) }
        val wentBack = places(from.wentBack) { inPermissionsWentBackNotice(it) }
        FlatInPermissionsPage.startInPermissionsPage(to)
        FlatInPermissionsPage.addHolders(to, holders)
        FlatInPermissionsPage.addNothing(to, from.nothing)
        from.checkedAt?.let { present { FlatInPermissionsPage.addCheckedAt(to, it) } }
        FlatInPermissionsPage.addNotes(to, notes)
        FlatInPermissionsPage.addSaid(to, said)
        FlatInPermissionsPage.addWentBack(to, wentBack)
        return FlatInPermissionsPage.endInPermissionsPage(to)
    }

    fun inPermissionsHolderRow(from: HolderRowOfPermissions): Int {
        val key = inPermissionsHolderKey(from.key)
        val name = from.name?.let { text(it) } ?: 0
        FlatInPermissionsHolderRow.startInPermissionsHolderRow(to)
        FlatInPermissionsHolderRow.addKey(to, key)
        FlatInPermissionsHolderRow.addName(to, name)
        FlatInPermissionsHolderRow.addNeedsId(to, from.needsId)
        FlatInPermissionsHolderRow.addCount(to, from.count)
        return FlatInPermissionsHolderRow.endInPermissionsHolderRow(to)
    }

    fun inPermissionsHolderKey(from: HolderKeyOfPermissions): Int = when (from) {
        is HolderKeyOfPermissions.Fonso -> {
            val fonso = text(from.fonso.text)
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Fonso)
            FlatInPermissionsHolderKey.addFonso(to, fonso)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        is HolderKeyOfPermissions.FonsoAndWorkers -> {
            val fonso = text(from.fonso.text)
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.FonsoAndWorkers)
            FlatInPermissionsHolderKey.addFonso(to, fonso)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        HolderKeyOfPermissions.AnyFonso -> {
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.AnyFonso)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        is HolderKeyOfPermissions.Project -> {
            val folder = text(from.folder)
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Project)
            FlatInPermissionsHolderKey.addFolder(to, folder)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        HolderKeyOfPermissions.Modules -> {
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Modules)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        is HolderKeyOfPermissions.Installed -> {
            val text = text(from.text)
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Installed)
            FlatInPermissionsHolderKey.addText(to, text)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        HolderKeyOfPermissions.Programs -> {
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Programs)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        HolderKeyOfPermissions.Flows -> {
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Flows)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        HolderKeyOfPermissions.Yours -> {
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Yours)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        HolderKeyOfPermissions.Others -> {
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Others)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
    }

    fun inPermissionsNote(from: NoteOfPermissions): Int = when (from) {
        is NoteOfPermissions.NotYetRead -> {
            val computer = inPermissionsComputerName(from.computer)
            FlatInPermissionsNote.startInPermissionsNote(to)
            FlatInPermissionsNote.addVariant(to, FlatInPermissionsNoteVariant.NotYetRead)
            FlatInPermissionsNote.addComputer(to, computer)
            from.since?.let { present { FlatInPermissionsNote.addSince(to, it) } }
            FlatInPermissionsNote.endInPermissionsNote(to)
        }
        is NoteOfPermissions.Silent -> {
            val computer = inPermissionsComputerName(from.computer)
            FlatInPermissionsNote.startInPermissionsNote(to)
            FlatInPermissionsNote.addVariant(to, FlatInPermissionsNoteVariant.Silent)
            FlatInPermissionsNote.addComputer(to, computer)
            from.since?.let { present { FlatInPermissionsNote.addSince(to, it) } }
            FlatInPermissionsNote.endInPermissionsNote(to)
        }
        is NoteOfPermissions.NotAllowed -> {
            val computer = inPermissionsComputerName(from.computer)
            FlatInPermissionsNote.startInPermissionsNote(to)
            FlatInPermissionsNote.addVariant(to, FlatInPermissionsNoteVariant.NotAllowed)
            FlatInPermissionsNote.addComputer(to, computer)
            FlatInPermissionsNote.endInPermissionsNote(to)
        }
        is NoteOfPermissions.StillStarting -> {
            val computer = inPermissionsComputerName(from.computer)
            FlatInPermissionsNote.startInPermissionsNote(to)
            FlatInPermissionsNote.addVariant(to, FlatInPermissionsNoteVariant.StillStarting)
            FlatInPermissionsNote.addComputer(to, computer)
            FlatInPermissionsNote.addTakesLong(to, from.takesLong)
            FlatInPermissionsNote.endInPermissionsNote(to)
        }
        is NoteOfPermissions.ModuleOff -> {
            val computer = inPermissionsComputerName(from.computer)
            val module = inPermissionsModule(from.module)
            FlatInPermissionsNote.startInPermissionsNote(to)
            FlatInPermissionsNote.addVariant(to, FlatInPermissionsNoteVariant.ModuleOff)
            FlatInPermissionsNote.addComputer(to, computer)
            FlatInPermissionsNote.addModule(to, module)
            from.readAt?.let { present { FlatInPermissionsNote.addReadAt(to, it) } }
            FlatInPermissionsNote.endInPermissionsNote(to)
        }
        is NoteOfPermissions.ModuleUnread -> {
            val computer = inPermissionsComputerName(from.computer)
            val module = inPermissionsModule(from.module)
            FlatInPermissionsNote.startInPermissionsNote(to)
            FlatInPermissionsNote.addVariant(to, FlatInPermissionsNoteVariant.ModuleUnread)
            FlatInPermissionsNote.addComputer(to, computer)
            FlatInPermissionsNote.addModule(to, module)
            FlatInPermissionsNote.addHasOlderRows(to, from.hasOlderRows)
            FlatInPermissionsNote.endInPermissionsNote(to)
        }
        is NoteOfPermissions.NotKept -> {
            val computer = inPermissionsComputerName(from.computer)
            val module = inPermissionsModule(from.module)
            FlatInPermissionsNote.startInPermissionsNote(to)
            FlatInPermissionsNote.addVariant(to, FlatInPermissionsNoteVariant.NotKept)
            FlatInPermissionsNote.addComputer(to, computer)
            FlatInPermissionsNote.addModule(to, module)
            FlatInPermissionsNote.addCount(to, from.count)
            FlatInPermissionsNote.endInPermissionsNote(to)
        }
        is NoteOfPermissions.ModuleIncomplete -> {
            val computer = inPermissionsComputerName(from.computer)
            val module = inPermissionsModule(from.module)
            FlatInPermissionsNote.startInPermissionsNote(to)
            FlatInPermissionsNote.addVariant(to, FlatInPermissionsNoteVariant.ModuleIncomplete)
            FlatInPermissionsNote.addComputer(to, computer)
            FlatInPermissionsNote.addModule(to, module)
            FlatInPermissionsNote.endInPermissionsNote(to)
        }
        is NoteOfPermissions.RowsUnreadable -> {
            val computer = inPermissionsComputerName(from.computer)
            val module = inPermissionsModule(from.module)
            FlatInPermissionsNote.startInPermissionsNote(to)
            FlatInPermissionsNote.addVariant(to, FlatInPermissionsNoteVariant.RowsUnreadable)
            FlatInPermissionsNote.addComputer(to, computer)
            FlatInPermissionsNote.addModule(to, module)
            FlatInPermissionsNote.addCount(to, from.count)
            FlatInPermissionsNote.endInPermissionsNote(to)
        }
    }

    fun inPermissionsComputerName(from: ComputerNameOfPermissions): Int {
        val key = text(from.key.text)
        val name = text(from.name)
        val mark = from.mark?.let { text(it) } ?: 0
        FlatInPermissionsComputerName.startInPermissionsComputerName(to)
        FlatInPermissionsComputerName.addKey(to, key)
        FlatInPermissionsComputerName.addName(to, name)
        FlatInPermissionsComputerName.addMark(to, mark)
        return FlatInPermissionsComputerName.endInPermissionsComputerName(to)
    }

    fun inPermissionsModule(from: ModuleOfPermissions): Int {
        val id = text(from.id)
        val name = text(from.name)
        FlatInPermissionsModule.startInPermissionsModule(to)
        FlatInPermissionsModule.addId(to, id)
        FlatInPermissionsModule.addName(to, name)
        return FlatInPermissionsModule.endInPermissionsModule(to)
    }

    fun inPermissionsSaid(from: SaidOfPermissions): Int {
        val computer = inPermissionsComputerName(from.computer)
        val module = inPermissionsModule(from.module)
        val subject = text(from.subject.text)
        val message = text(from.message.text)
        FlatInPermissionsSaid.startInPermissionsSaid(to)
        FlatInPermissionsSaid.addId(to, from.id)
        FlatInPermissionsSaid.addComputer(to, computer)
        FlatInPermissionsSaid.addModule(to, module)
        FlatInPermissionsSaid.addSubject(to, subject)
        FlatInPermissionsSaid.addMessage(to, message)
        return FlatInPermissionsSaid.endInPermissionsSaid(to)
    }

    fun inPermissionsWentBackNotice(from: WentBackNoticeOfPermissions): Int {
        val computer = inPermissionsComputerName(from.computer)
        FlatInPermissionsWentBackNotice.startInPermissionsWentBackNotice(to)
        FlatInPermissionsWentBackNotice.addComputer(to, computer)
        FlatInPermissionsWentBackNotice.addToMs(to, from.toMs)
        FlatInPermissionsWentBackNotice.addNoticedAtMs(to, from.noticedAtMs)
        FlatInPermissionsWentBackNotice.addCanDismiss(to, from.canDismiss)
        return FlatInPermissionsWentBackNotice.endInPermissionsWentBackNotice(to)
    }

    fun inPermissionsHolderPage(from: HolderPageOfPermissions): Int {
        val holder = inPermissionsHolderRow(from.holder)
        val rows = places(from.rows) { inPermissionsRow(it) }
        val notes = places(from.notes) { inPermissionsNote(it) }
        val said = places(from.said) { inPermissionsSaid(it) }
        val confirmAll = places(from.confirmAll) { inPermissionsConfirmAll(it) }
        FlatInPermissionsHolderPage.startInPermissionsHolderPage(to)
        FlatInPermissionsHolderPage.addHolder(to, holder)
        FlatInPermissionsHolderPage.addRows(to, rows)
        from.checkedAt?.let { present { FlatInPermissionsHolderPage.addCheckedAt(to, it) } }
        FlatInPermissionsHolderPage.addNotes(to, notes)
        FlatInPermissionsHolderPage.addSaid(to, said)
        from.changesAt?.let { present { FlatInPermissionsHolderPage.addChangesAt(to, it) } }
        FlatInPermissionsHolderPage.addConfirmAll(to, confirmAll)
        return FlatInPermissionsHolderPage.endInPermissionsHolderPage(to)
    }

    fun inPermissionsRow(from: RowOfPermissions): Int {
        val key = text(from.key.text)
        val parent = from.parent?.let { text(it.text) } ?: 0
        val holder = inPermissionsHolderKey(from.holder)
        val heldBy = from.heldBy?.let { text(it.text) } ?: 0
        val subject = text(from.subject.text)
        val sentence = from.sentence?.let { text(it.text) } ?: 0
        val line = from.line?.let { text(it.text) } ?: 0
        val read = from.read?.let { inPermissionsPermissionText(it) } ?: 0
        val module = inPermissionsModule(from.module)
        val identity = from.identity?.let { inPermissionsPermissionIdentity(it) } ?: 0
        val methods = places(from.methods) { text(it) }
        val mail = from.mail?.let { inPermissionsMail(it) } ?: 0
        val ends = inPermissionsEnds(from.ends)
        val fonsoIsOn = from.fonsoIsOn?.let { inPermissionsComputerName(it) } ?: 0
        val places = places(from.places) { inPermissionsPlace(it) }
        val elsewhere = places(from.elsewhere) { inPermissionsElsewhere(it) }
        val removedOnlyOn = from.removedOnlyOn?.let { text(it.text) } ?: 0
        FlatInPermissionsRow.startInPermissionsRow(to)
        FlatInPermissionsRow.addKey(to, key)
        FlatInPermissionsRow.addParent(to, parent)
        FlatInPermissionsRow.addHolder(to, holder)
        FlatInPermissionsRow.addHeldBy(to, heldBy)
        FlatInPermissionsRow.addThroughWorker(to, from.throughWorker)
        FlatInPermissionsRow.addSubject(to, subject)
        FlatInPermissionsRow.addSentence(to, sentence)
        FlatInPermissionsRow.addLine(to, line)
        FlatInPermissionsRow.addRead(to, read)
        FlatInPermissionsRow.addModule(to, module)
        FlatInPermissionsRow.addIdentity(to, identity)
        FlatInPermissionsRow.addBroad(to, from.broad)
        FlatInPermissionsRow.addEffect(to, from.effect.ordinal)
        FlatInPermissionsRow.addEverywhere(to, from.everywhere)
        FlatInPermissionsRow.addCounts(to, from.counts)
        FlatInPermissionsRow.addMethods(to, methods)
        FlatInPermissionsRow.addMail(to, mail)
        FlatInPermissionsRow.addEnds(to, ends)
        FlatInPermissionsRow.addFonsoIsOn(to, fonsoIsOn)
        FlatInPermissionsRow.addPlaces(to, places)
        FlatInPermissionsRow.addElsewhere(to, elsewhere)
        FlatInPermissionsRow.addRevoked(to, from.revoked)
        FlatInPermissionsRow.addRemovedOnlyOn(to, removedOnlyOn)
        FlatInPermissionsRow.addOffer(to, from.offer.ordinal)
        return FlatInPermissionsRow.endInPermissionsRow(to)
    }

    fun inPermissionsPermissionText(from: PermissionTextOfPermissions): Int {
        val subject = from.subject?.let { places(it, evenIfEmpty = true) { all.causes.inCausesParagraph(it) } } ?: 0
        val scope = from.scope?.let { places(it, evenIfEmpty = true) { all.causes.inCausesParagraph(it) } } ?: 0
        val line = from.line?.let { places(it, evenIfEmpty = true) { all.causes.inCausesParagraph(it) } } ?: 0
        val removalNote = from.removalNote?.let { places(it, evenIfEmpty = true) { all.causes.inCausesParagraph(it) } } ?: 0
        FlatInPermissionsPermissionText.startInPermissionsPermissionText(to)
        FlatInPermissionsPermissionText.addSubject(to, subject)
        FlatInPermissionsPermissionText.addScope(to, scope)
        FlatInPermissionsPermissionText.addLine(to, line)
        FlatInPermissionsPermissionText.addRemovalNote(to, removalNote)
        return FlatInPermissionsPermissionText.endInPermissionsPermissionText(to)
    }

    fun inPermissionsPermissionIdentity(from: PermissionIdentityOfPermissions): Int = when (from) {
        PermissionIdentityOfPermissions.GitHub -> {
            FlatInPermissionsPermissionIdentity.startInPermissionsPermissionIdentity(to)
            FlatInPermissionsPermissionIdentity.addVariant(to, FlatInPermissionsPermissionIdentityVariant.GitHub)
            FlatInPermissionsPermissionIdentity.endInPermissionsPermissionIdentity(to)
        }
        is PermissionIdentityOfPermissions.Plugin -> {
            val id = text(from.id)
            FlatInPermissionsPermissionIdentity.startInPermissionsPermissionIdentity(to)
            FlatInPermissionsPermissionIdentity.addVariant(to, FlatInPermissionsPermissionIdentityVariant.Plugin)
            FlatInPermissionsPermissionIdentity.addId(to, id)
            FlatInPermissionsPermissionIdentity.endInPermissionsPermissionIdentity(to)
        }
    }

    fun inPermissionsMail(from: MailOfPermissions): Int = when (from) {
        is MailOfPermissions.Rule -> {
            val rule = inPermissionsMailRule(from.rule)
            FlatInPermissionsMail.startInPermissionsMail(to)
            FlatInPermissionsMail.addVariant(to, FlatInPermissionsMailVariant.Rule)
            FlatInPermissionsMail.addRule(to, rule)
            FlatInPermissionsMail.endInPermissionsMail(to)
        }
        is MailOfPermissions.Unreadable -> {
            val id = text(from.id)
            FlatInPermissionsMail.startInPermissionsMail(to)
            FlatInPermissionsMail.addVariant(to, FlatInPermissionsMailVariant.Unreadable)
            FlatInPermissionsMail.addId(to, id)
            FlatInPermissionsMail.endInPermissionsMail(to)
        }
    }

    fun inPermissionsMailRule(from: MailRuleOfPermissions): Int {
        val account = text(from.account)
        val itsFrom = places(from.from) { text(it) }
        val itsTo = inPermissionsMailTo(from.to)
        val connection = from.connection?.let { text(it) } ?: 0
        val sentFrom = from.sentFrom?.let { inPermissionsWhichComputer(it) } ?: 0
        FlatInPermissionsMailRule.startInPermissionsMailRule(to)
        FlatInPermissionsMailRule.addAccount(to, account)
        FlatInPermissionsMailRule.addFrom(to, itsFrom)
        FlatInPermissionsMailRule.addTo(to, itsTo)
        FlatInPermissionsMailRule.addConnection(to, connection)
        FlatInPermissionsMailRule.addSentFrom(to, sentFrom)
        FlatInPermissionsMailRule.addReadsLikeAnother(to, from.readsLikeAnother)
        return FlatInPermissionsMailRule.endInPermissionsMailRule(to)
    }

    fun inPermissionsMailTo(from: MailToOfPermissions): Int = when (from) {
        is MailToOfPermissions.Address -> {
            val address = text(from.address)
            FlatInPermissionsMailTo.startInPermissionsMailTo(to)
            FlatInPermissionsMailTo.addVariant(to, FlatInPermissionsMailToVariant.Address)
            FlatInPermissionsMailTo.addAddress(to, address)
            FlatInPermissionsMailTo.endInPermissionsMailTo(to)
        }
        is MailToOfPermissions.AnyoneAt -> {
            val domain = text(from.domain)
            FlatInPermissionsMailTo.startInPermissionsMailTo(to)
            FlatInPermissionsMailTo.addVariant(to, FlatInPermissionsMailToVariant.AnyoneAt)
            FlatInPermissionsMailTo.addDomain(to, domain)
            FlatInPermissionsMailTo.endInPermissionsMailTo(to)
        }
        MailToOfPermissions.Anyone -> {
            FlatInPermissionsMailTo.startInPermissionsMailTo(to)
            FlatInPermissionsMailTo.addVariant(to, FlatInPermissionsMailToVariant.Anyone)
            FlatInPermissionsMailTo.endInPermissionsMailTo(to)
        }
        is MailToOfPermissions.RepliesTo -> {
            val address = text(from.address)
            FlatInPermissionsMailTo.startInPermissionsMailTo(to)
            FlatInPermissionsMailTo.addVariant(to, FlatInPermissionsMailToVariant.RepliesTo)
            FlatInPermissionsMailTo.addAddress(to, address)
            FlatInPermissionsMailTo.endInPermissionsMailTo(to)
        }
    }

    fun inPermissionsWhichComputer(from: WhichComputerOfPermissions): Int {
        val paired = from.paired?.let { inPermissionsComputerName(it) } ?: 0
        val name = from.name?.let { text(it) } ?: 0
        val shortId = text(from.shortId)
        FlatInPermissionsWhichComputer.startInPermissionsWhichComputer(to)
        FlatInPermissionsWhichComputer.addPaired(to, paired)
        FlatInPermissionsWhichComputer.addName(to, name)
        FlatInPermissionsWhichComputer.addShortId(to, shortId)
        return FlatInPermissionsWhichComputer.endInPermissionsWhichComputer(to)
    }

    fun inPermissionsEnds(from: EndsOfPermissions): Int {
        FlatInPermissionsEnds.startInPermissionsEnds(to)
        from.at?.let { present { FlatInPermissionsEnds.addAt(to, it) } }
        FlatInPermissionsEnds.addOver(to, from.over)
        from.with?.let { present { FlatInPermissionsEnds.addWith(to, it.ordinal) } }
        return FlatInPermissionsEnds.endInPermissionsEnds(to)
    }

    fun inPermissionsPlace(from: PlaceOfPermissions): Int {
        val computer = inPermissionsComputerName(from.computer)
        val seen = inPermissionsSeen(from.seen)
        val state = inPermissionsPlaceState(from.state)
        val stoppedBy = from.stoppedBy?.let { inPermissionsStoppedBy(it) } ?: 0
        val problem = from.problem?.let { text(it.text) } ?: 0
        val readProblem = from.readProblem?.let { places(it, evenIfEmpty = true) { all.causes.inCausesParagraph(it) } } ?: 0
        FlatInPermissionsPlace.startInPermissionsPlace(to)
        FlatInPermissionsPlace.addComputer(to, computer)
        FlatInPermissionsPlace.addSeen(to, seen)
        FlatInPermissionsPlace.addState(to, state)
        FlatInPermissionsPlace.addStoppedBy(to, stoppedBy)
        from.waiting?.let { present { FlatInPermissionsPlace.addWaiting(to, it.ordinal) } }
        FlatInPermissionsPlace.addCanConfirm(to, from.canConfirm)
        FlatInPermissionsPlace.addProblem(to, problem)
        FlatInPermissionsPlace.addReadProblem(to, readProblem)
        return FlatInPermissionsPlace.endInPermissionsPlace(to)
    }

    fun inPermissionsSeen(from: SeenOfPermissions): Int = when (from) {
        SeenOfPermissions.WithTheList -> {
            FlatInPermissionsSeen.startInPermissionsSeen(to)
            FlatInPermissionsSeen.addVariant(to, FlatInPermissionsSeenVariant.WithTheList)
            FlatInPermissionsSeen.endInPermissionsSeen(to)
        }
        is SeenOfPermissions.NotSince -> {
            FlatInPermissionsSeen.startInPermissionsSeen(to)
            FlatInPermissionsSeen.addVariant(to, FlatInPermissionsSeenVariant.NotSince)
            from.at?.let { present { FlatInPermissionsSeen.addAt(to, it) } }
            FlatInPermissionsSeen.endInPermissionsSeen(to)
        }
    }

    fun inPermissionsPlaceState(from: PlaceStateOfPermissions): Int = when (from) {
        PlaceStateOfPermissions.Allowed -> {
            FlatInPermissionsPlaceState.startInPermissionsPlaceState(to)
            FlatInPermissionsPlaceState.addVariant(to, FlatInPermissionsPlaceStateVariant.Allowed)
            FlatInPermissionsPlaceState.endInPermissionsPlaceState(to)
        }
        is PlaceStateOfPermissions.Revoking -> {
            FlatInPermissionsPlaceState.startInPermissionsPlaceState(to)
            FlatInPermissionsPlaceState.addVariant(to, FlatInPermissionsPlaceStateVariant.Revoking)
            FlatInPermissionsPlaceState.addAsksThePerson(to, from.asksThePerson)
            FlatInPermissionsPlaceState.endInPermissionsPlaceState(to)
        }
        is PlaceStateOfPermissions.Revoked -> {
            FlatInPermissionsPlaceState.startInPermissionsPlaceState(to)
            FlatInPermissionsPlaceState.addVariant(to, FlatInPermissionsPlaceStateVariant.Revoked)
            FlatInPermissionsPlaceState.addStopping(to, from.stopping)
            FlatInPermissionsPlaceState.endInPermissionsPlaceState(to)
        }
        is PlaceStateOfPermissions.Pending -> {
            val message = from.message?.let { text(it.text) } ?: 0
            FlatInPermissionsPlaceState.startInPermissionsPlaceState(to)
            FlatInPermissionsPlaceState.addVariant(to, FlatInPermissionsPlaceStateVariant.Pending)
            from.since?.let { present { FlatInPermissionsPlaceState.addSince(to, it) } }
            FlatInPermissionsPlaceState.addMessage(to, message)
            FlatInPermissionsPlaceState.endInPermissionsPlaceState(to)
        }
        PlaceStateOfPermissions.NotKnown -> {
            FlatInPermissionsPlaceState.startInPermissionsPlaceState(to)
            FlatInPermissionsPlaceState.addVariant(to, FlatInPermissionsPlaceStateVariant.NotKnown)
            FlatInPermissionsPlaceState.endInPermissionsPlaceState(to)
        }
        PlaceStateOfPermissions.NotReached -> {
            FlatInPermissionsPlaceState.startInPermissionsPlaceState(to)
            FlatInPermissionsPlaceState.addVariant(to, FlatInPermissionsPlaceStateVariant.NotReached)
            FlatInPermissionsPlaceState.endInPermissionsPlaceState(to)
        }
        is PlaceStateOfPermissions.NotRevoked -> {
            val why = inPermissionsNotRevoked(from.why)
            FlatInPermissionsPlaceState.startInPermissionsPlaceState(to)
            FlatInPermissionsPlaceState.addVariant(to, FlatInPermissionsPlaceStateVariant.NotRevoked)
            FlatInPermissionsPlaceState.addWhy(to, why)
            FlatInPermissionsPlaceState.endInPermissionsPlaceState(to)
        }
        is PlaceStateOfPermissions.Kept -> {
            val kept = inPermissionsKept(from.kept)
            FlatInPermissionsPlaceState.startInPermissionsPlaceState(to)
            FlatInPermissionsPlaceState.addVariant(to, FlatInPermissionsPlaceStateVariant.Kept)
            FlatInPermissionsPlaceState.addKept(to, kept)
            FlatInPermissionsPlaceState.endInPermissionsPlaceState(to)
        }
        is PlaceStateOfPermissions.Signed -> {
            FlatInPermissionsPlaceState.startInPermissionsPlaceState(to)
            FlatInPermissionsPlaceState.addVariant(to, FlatInPermissionsPlaceStateVariant.Signed)
            FlatInPermissionsPlaceState.addChange(to, from.change.ordinal)
            FlatInPermissionsPlaceState.addState(to, from.state.ordinal)
            FlatInPermissionsPlaceState.endInPermissionsPlaceState(to)
        }
    }

    fun inPermissionsNotRevoked(from: NotRevokedOfPermissions): Int = when (from) {
        NotRevokedOfPermissions.NotVerified -> {
            FlatInPermissionsNotRevoked.startInPermissionsNotRevoked(to)
            FlatInPermissionsNotRevoked.addVariant(to, FlatInPermissionsNotRevokedVariant.NotVerified)
            FlatInPermissionsNotRevoked.endInPermissionsNotRevoked(to)
        }
        NotRevokedOfPermissions.RowChanged -> {
            FlatInPermissionsNotRevoked.startInPermissionsNotRevoked(to)
            FlatInPermissionsNotRevoked.addVariant(to, FlatInPermissionsNotRevokedVariant.RowChanged)
            FlatInPermissionsNotRevoked.endInPermissionsNotRevoked(to)
        }
        NotRevokedOfPermissions.Unavailable -> {
            FlatInPermissionsNotRevoked.startInPermissionsNotRevoked(to)
            FlatInPermissionsNotRevoked.addVariant(to, FlatInPermissionsNotRevokedVariant.Unavailable)
            FlatInPermissionsNotRevoked.endInPermissionsNotRevoked(to)
        }
        is NotRevokedOfPermissions.Refused -> {
            val code = from.code?.let { text(it) } ?: 0
            FlatInPermissionsNotRevoked.startInPermissionsNotRevoked(to)
            FlatInPermissionsNotRevoked.addVariant(to, FlatInPermissionsNotRevokedVariant.Refused)
            FlatInPermissionsNotRevoked.addCode(to, code)
            FlatInPermissionsNotRevoked.endInPermissionsNotRevoked(to)
        }
    }

    fun inPermissionsKept(from: KeptOfPermissions): Int = when (from) {
        KeptOfPermissions.Here -> {
            FlatInPermissionsKept.startInPermissionsKept(to)
            FlatInPermissionsKept.addVariant(to, FlatInPermissionsKeptVariant.Here)
            FlatInPermissionsKept.endInPermissionsKept(to)
        }
        is KeptOfPermissions.Removing -> {
            val on = places(from.on) { inPermissionsRemovalOn(it) }
            FlatInPermissionsKept.startInPermissionsKept(to)
            FlatInPermissionsKept.addVariant(to, FlatInPermissionsKeptVariant.Removing)
            FlatInPermissionsKept.addOn(to, on)
            FlatInPermissionsKept.endInPermissionsKept(to)
        }
        is KeptOfPermissions.Everywhere -> {
            val on = places(from.on) { inPermissionsRemovalOn(it) }
            FlatInPermissionsKept.startInPermissionsKept(to)
            FlatInPermissionsKept.addVariant(to, FlatInPermissionsKeptVariant.Everywhere)
            FlatInPermissionsKept.addOn(to, on)
            FlatInPermissionsKept.endInPermissionsKept(to)
        }
        is KeptOfPermissions.Failed -> {
            val failedOn = places(from.on) { inPermissionsAllowedOn(it) }
            FlatInPermissionsKept.startInPermissionsKept(to)
            FlatInPermissionsKept.addVariant(to, FlatInPermissionsKeptVariant.Failed)
            FlatInPermissionsKept.addFailedOn(to, failedOn)
            FlatInPermissionsKept.endInPermissionsKept(to)
        }
        KeptOfPermissions.Unreadable -> {
            FlatInPermissionsKept.startInPermissionsKept(to)
            FlatInPermissionsKept.addVariant(to, FlatInPermissionsKeptVariant.Unreadable)
            FlatInPermissionsKept.endInPermissionsKept(to)
        }
    }

    fun inPermissionsRemovalOn(from: RemovalOnOfPermissions): Int {
        val computer = inPermissionsWhichComputer(from.computer)
        FlatInPermissionsRemovalOn.startInPermissionsRemovalOn(to)
        FlatInPermissionsRemovalOn.addComputer(to, computer)
        FlatInPermissionsRemovalOn.addState(to, from.state.ordinal)
        return FlatInPermissionsRemovalOn.endInPermissionsRemovalOn(to)
    }

    fun inPermissionsAllowedOn(from: AllowedOnOfPermissions): Int {
        val computer = inPermissionsWhichComputer(from.computer)
        FlatInPermissionsAllowedOn.startInPermissionsAllowedOn(to)
        FlatInPermissionsAllowedOn.addComputer(to, computer)
        FlatInPermissionsAllowedOn.addState(to, from.state.ordinal)
        return FlatInPermissionsAllowedOn.endInPermissionsAllowedOn(to)
    }

    fun inPermissionsStoppedBy(from: StoppedByOfPermissions): Int = when (from) {
        is StoppedByOfPermissions.Refusal -> {
            val otherRow = inPermissionsOtherRow(from.otherRow)
            FlatInPermissionsStoppedBy.startInPermissionsStoppedBy(to)
            FlatInPermissionsStoppedBy.addVariant(to, FlatInPermissionsStoppedByVariant.Refusal)
            FlatInPermissionsStoppedBy.addOtherRow(to, otherRow)
            FlatInPermissionsStoppedBy.endInPermissionsStoppedBy(to)
        }
        StoppedByOfPermissions.Another -> {
            FlatInPermissionsStoppedBy.startInPermissionsStoppedBy(to)
            FlatInPermissionsStoppedBy.addVariant(to, FlatInPermissionsStoppedByVariant.Another)
            FlatInPermissionsStoppedBy.endInPermissionsStoppedBy(to)
        }
    }

    fun inPermissionsOtherRow(from: OtherRowOfPermissions): Int {
        val row = text(from.row.text)
        val holder = inPermissionsHolderKey(from.holder)
        val words = text(from.words.text)
        val mail = from.mail?.let { inPermissionsMail(it) } ?: 0
        FlatInPermissionsOtherRow.startInPermissionsOtherRow(to)
        FlatInPermissionsOtherRow.addRow(to, row)
        FlatInPermissionsOtherRow.addHolder(to, holder)
        FlatInPermissionsOtherRow.addWords(to, words)
        FlatInPermissionsOtherRow.addNamesActions(to, from.namesActions)
        FlatInPermissionsOtherRow.addMail(to, mail)
        return FlatInPermissionsOtherRow.endInPermissionsOtherRow(to)
    }

    fun inPermissionsElsewhere(from: ElsewhereOfPermissions): Int {
        val computer = inPermissionsWhichComputer(from.computer)
        FlatInPermissionsElsewhere.startInPermissionsElsewhere(to)
        FlatInPermissionsElsewhere.addComputer(to, computer)
        FlatInPermissionsElsewhere.addState(to, from.state.ordinal)
        FlatInPermissionsElsewhere.addWhy(to, from.why.ordinal)
        return FlatInPermissionsElsewhere.endInPermissionsElsewhere(to)
    }

    fun inPermissionsConfirmAll(from: ConfirmAllOfPermissions): Int {
        val computer = inPermissionsComputerName(from.computer)
        FlatInPermissionsConfirmAll.startInPermissionsConfirmAll(to)
        FlatInPermissionsConfirmAll.addComputer(to, computer)
        FlatInPermissionsConfirmAll.addCount(to, from.count)
        return FlatInPermissionsConfirmAll.endInPermissionsConfirmAll(to)
    }

    fun inPermissionsFound(from: FoundOfPermissions): Int {
        val holder = inPermissionsHolderRow(from.holder)
        val rows = places(from.rows) { inPermissionsRow(it) }
        FlatInPermissionsFound.startInPermissionsFound(to)
        FlatInPermissionsFound.addHolder(to, holder)
        FlatInPermissionsFound.addRows(to, rows)
        return FlatInPermissionsFound.endInPermissionsFound(to)
    }

    fun inPermissionsAsking(from: AskingOfPermissions): Int = when (from) {
        AskingOfPermissions.Reading -> {
            FlatInPermissionsAsking.startInPermissionsAsking(to)
            FlatInPermissionsAsking.addVariant(to, FlatInPermissionsAskingVariant.Reading)
            FlatInPermissionsAsking.endInPermissionsAsking(to)
        }
        is AskingOfPermissions.Ask -> {
            val question = inPermissionsQuestion(from.question)
            FlatInPermissionsAsking.startInPermissionsAsking(to)
            FlatInPermissionsAsking.addVariant(to, FlatInPermissionsAskingVariant.Ask)
            FlatInPermissionsAsking.addQuestion(to, question)
            FlatInPermissionsAsking.endInPermissionsAsking(to)
        }
        is AskingOfPermissions.Sign -> {
            val sheet = inPermissionsSheet(from.sheet)
            FlatInPermissionsAsking.startInPermissionsAsking(to)
            FlatInPermissionsAsking.addVariant(to, FlatInPermissionsAskingVariant.Sign)
            FlatInPermissionsAsking.addSheet(to, sheet)
            FlatInPermissionsAsking.endInPermissionsAsking(to)
        }
        is AskingOfPermissions.NothingLeft -> {
            val list = places(from.list) { inPermissionsLeftOut(it) }
            FlatInPermissionsAsking.startInPermissionsAsking(to)
            FlatInPermissionsAsking.addVariant(to, FlatInPermissionsAskingVariant.NothingLeft)
            FlatInPermissionsAsking.addList(to, list)
            FlatInPermissionsAsking.endInPermissionsAsking(to)
        }
        is AskingOfPermissions.CantSign -> {
            val computer = inPermissionsComputerName(from.computer)
            FlatInPermissionsAsking.startInPermissionsAsking(to)
            FlatInPermissionsAsking.addVariant(to, FlatInPermissionsAskingVariant.CantSign)
            FlatInPermissionsAsking.addComputer(to, computer)
            FlatInPermissionsAsking.endInPermissionsAsking(to)
        }
        AskingOfPermissions.Over -> {
            FlatInPermissionsAsking.startInPermissionsAsking(to)
            FlatInPermissionsAsking.addVariant(to, FlatInPermissionsAskingVariant.Over)
            FlatInPermissionsAsking.endInPermissionsAsking(to)
        }
        AskingOfPermissions.NotHere -> {
            FlatInPermissionsAsking.startInPermissionsAsking(to)
            FlatInPermissionsAsking.addVariant(to, FlatInPermissionsAskingVariant.NotHere)
            FlatInPermissionsAsking.endInPermissionsAsking(to)
        }
        is AskingOfPermissions.NoAnswer -> {
            val computer = inPermissionsComputerName(from.computer)
            FlatInPermissionsAsking.startInPermissionsAsking(to)
            FlatInPermissionsAsking.addVariant(to, FlatInPermissionsAskingVariant.NoAnswer)
            FlatInPermissionsAsking.addComputer(to, computer)
            FlatInPermissionsAsking.endInPermissionsAsking(to)
        }
        is AskingOfPermissions.NotAllowed -> {
            val computer = inPermissionsComputerName(from.computer)
            FlatInPermissionsAsking.startInPermissionsAsking(to)
            FlatInPermissionsAsking.addVariant(to, FlatInPermissionsAskingVariant.NotAllowed)
            FlatInPermissionsAsking.addComputer(to, computer)
            FlatInPermissionsAsking.endInPermissionsAsking(to)
        }
        is AskingOfPermissions.CantRead -> {
            val computer = inPermissionsComputerName(from.computer)
            val module = inPermissionsModule(from.module)
            FlatInPermissionsAsking.startInPermissionsAsking(to)
            FlatInPermissionsAsking.addVariant(to, FlatInPermissionsAskingVariant.CantRead)
            FlatInPermissionsAsking.addComputer(to, computer)
            FlatInPermissionsAsking.addModule(to, module)
            FlatInPermissionsAsking.endInPermissionsAsking(to)
        }
    }

    fun inPermissionsQuestion(from: QuestionOfPermissions): Int {
        val row = text(from.row.text)
        val holder = inPermissionsHolderKey(from.holder)
        val holderName = from.holderName?.let { text(it) } ?: 0
        val heldBy = from.heldBy?.let { text(it.text) } ?: 0
        val subject = text(from.subject.text)
        val sentence = from.sentence?.let { text(it.text) } ?: 0
        val read = from.read?.let { inPermissionsPermissionText(it) } ?: 0
        val mail = from.mail?.let { inPermissionsMail(it) } ?: 0
        val removalNote = from.removalNote?.let { text(it.text) } ?: 0
        val countsAgain = places(from.countsAgain) { inPermissionsOtherRow(it) }
        val choices = places(from.choices) { inPermissionsChoice(it) }
        val fleetTargets = places(from.fleetTargets) { inPermissionsWhichComputer(it) }
        val silent = places(from.silent) { inPermissionsComputerName(it) }
        val elsewhere = places(from.elsewhere) { inPermissionsElsewhere(it) }
        FlatInPermissionsQuestion.startInPermissionsQuestion(to)
        FlatInPermissionsQuestion.addId(to, from.id.number)
        FlatInPermissionsQuestion.addChange(to, from.change.ordinal)
        FlatInPermissionsQuestion.addRow(to, row)
        FlatInPermissionsQuestion.addHolder(to, holder)
        FlatInPermissionsQuestion.addHolderName(to, holderName)
        FlatInPermissionsQuestion.addNeedsId(to, from.needsId)
        FlatInPermissionsQuestion.addHeldBy(to, heldBy)
        FlatInPermissionsQuestion.addSubject(to, subject)
        FlatInPermissionsQuestion.addSentence(to, sentence)
        FlatInPermissionsQuestion.addNamesActions(to, from.namesActions)
        FlatInPermissionsQuestion.addRead(to, read)
        FlatInPermissionsQuestion.addMail(to, mail)
        FlatInPermissionsQuestion.addRemovalNote(to, removalNote)
        FlatInPermissionsQuestion.addAsksAgain(to, from.asksAgain)
        FlatInPermissionsQuestion.addCountsAgain(to, countsAgain)
        FlatInPermissionsQuestion.addChoices(to, choices)
        FlatInPermissionsQuestion.addFleetTargets(to, fleetTargets)
        FlatInPermissionsQuestion.addSilent(to, silent)
        FlatInPermissionsQuestion.addElsewhere(to, elsewhere)
        return FlatInPermissionsQuestion.endInPermissionsQuestion(to)
    }

    fun inPermissionsChoice(from: ChoiceOfPermissions): Int = when (from) {
        ChoiceOfPermissions.Everywhere -> {
            FlatInPermissionsChoice.startInPermissionsChoice(to)
            FlatInPermissionsChoice.addVariant(to, FlatInPermissionsChoiceVariant.Everywhere)
            FlatInPermissionsChoice.endInPermissionsChoice(to)
        }
        is ChoiceOfPermissions.These -> {
            val computers = places(from.computers) { inPermissionsComputerName(it) }
            FlatInPermissionsChoice.startInPermissionsChoice(to)
            FlatInPermissionsChoice.addVariant(to, FlatInPermissionsChoiceVariant.These)
            FlatInPermissionsChoice.addComputers(to, computers)
            FlatInPermissionsChoice.endInPermissionsChoice(to)
        }
        is ChoiceOfPermissions.Only -> {
            val computer = inPermissionsComputerName(from.computer)
            FlatInPermissionsChoice.startInPermissionsChoice(to)
            FlatInPermissionsChoice.addVariant(to, FlatInPermissionsChoiceVariant.Only)
            FlatInPermissionsChoice.addComputer(to, computer)
            FlatInPermissionsChoice.endInPermissionsChoice(to)
        }
    }

    fun inPermissionsSheet(from: SheetOfPermissions): Int {
        val computer = inPermissionsComputerName(from.computer)
        val holder = inPermissionsHolderKey(from.holder)
        val holderName = from.holderName?.let { text(it) } ?: 0
        val parts = places(from.parts) { inPermissionsSheetPart(it) }
        val leftOut = places(from.leftOut) { inPermissionsLeftOut(it) }
        val countsAgain = places(from.countsAgain) { inPermissionsOtherRow(it) }
        val notKnown = places(from.notKnown) { inPermissionsNote(it) }
        val state = inPermissionsSheetState(from.state)
        FlatInPermissionsSheet.startInPermissionsSheet(to)
        FlatInPermissionsSheet.addId(to, from.id.number)
        FlatInPermissionsSheet.addChange(to, from.change.ordinal)
        FlatInPermissionsSheet.addComputer(to, computer)
        FlatInPermissionsSheet.addHolder(to, holder)
        FlatInPermissionsSheet.addHolderName(to, holderName)
        FlatInPermissionsSheet.addNeedsId(to, from.needsId)
        FlatInPermissionsSheet.addParts(to, parts)
        FlatInPermissionsSheet.addBelongsTogether(to, from.belongsTogether)
        from.waiting?.let { present { FlatInPermissionsSheet.addWaiting(to, it) } }
        FlatInPermissionsSheet.addLeftOut(to, leftOut)
        FlatInPermissionsSheet.addAsksAgain(to, from.asksAgain)
        FlatInPermissionsSheet.addCountsAgain(to, countsAgain)
        FlatInPermissionsSheet.addNotKnown(to, notKnown)
        FlatInPermissionsSheet.addState(to, state)
        return FlatInPermissionsSheet.endInPermissionsSheet(to)
    }

    fun inPermissionsSheetPart(from: SheetPartOfPermissions): Int {
        val lines = places(from.lines) { all.signed.inSignedPermissionLine(it) }
        val computers = from.computers?.let { places(it, evenIfEmpty = true) { all.signed.inSignedComputer(it) } } ?: 0
        FlatInPermissionsSheetPart.startInPermissionsSheetPart(to)
        FlatInPermissionsSheetPart.addLines(to, lines)
        FlatInPermissionsSheetPart.addComputers(to, computers)
        from.endsAtMs?.let { present { FlatInPermissionsSheetPart.addEndsAtMs(to, it) } }
        return FlatInPermissionsSheetPart.endInPermissionsSheetPart(to)
    }

    fun inPermissionsLeftOut(from: LeftOutOfPermissions): Int {
        val row = inPermissionsOtherRow(from.row)
        val why = inPermissionsWhyLeftOut(from.why)
        FlatInPermissionsLeftOut.startInPermissionsLeftOut(to)
        FlatInPermissionsLeftOut.addRow(to, row)
        FlatInPermissionsLeftOut.addWhy(to, why)
        return FlatInPermissionsLeftOut.endInPermissionsLeftOut(to)
    }

    fun inPermissionsWhyLeftOut(from: WhyLeftOutOfPermissions): Int = when (from) {
        WhyLeftOutOfPermissions.Changed -> {
            FlatInPermissionsWhyLeftOut.startInPermissionsWhyLeftOut(to)
            FlatInPermissionsWhyLeftOut.addVariant(to, FlatInPermissionsWhyLeftOutVariant.Changed)
            FlatInPermissionsWhyLeftOut.endInPermissionsWhyLeftOut(to)
        }
        is WhyLeftOutOfPermissions.ModuleAway -> {
            val module = inPermissionsModule(from.module)
            val computer = inPermissionsComputerName(from.computer)
            FlatInPermissionsWhyLeftOut.startInPermissionsWhyLeftOut(to)
            FlatInPermissionsWhyLeftOut.addVariant(to, FlatInPermissionsWhyLeftOutVariant.ModuleAway)
            FlatInPermissionsWhyLeftOut.addModule(to, module)
            FlatInPermissionsWhyLeftOut.addComputer(to, computer)
            FlatInPermissionsWhyLeftOut.endInPermissionsWhyLeftOut(to)
        }
        WhyLeftOutOfPermissions.NotReady -> {
            FlatInPermissionsWhyLeftOut.startInPermissionsWhyLeftOut(to)
            FlatInPermissionsWhyLeftOut.addVariant(to, FlatInPermissionsWhyLeftOutVariant.NotReady)
            FlatInPermissionsWhyLeftOut.endInPermissionsWhyLeftOut(to)
        }
        is WhyLeftOutOfPermissions.NotBefore -> {
            FlatInPermissionsWhyLeftOut.startInPermissionsWhyLeftOut(to)
            FlatInPermissionsWhyLeftOut.addVariant(to, FlatInPermissionsWhyLeftOutVariant.NotBefore)
            from.number?.let { present { FlatInPermissionsWhyLeftOut.addNumber(to, it) } }
            FlatInPermissionsWhyLeftOut.endInPermissionsWhyLeftOut(to)
        }
        WhyLeftOutOfPermissions.NotPossible -> {
            FlatInPermissionsWhyLeftOut.startInPermissionsWhyLeftOut(to)
            FlatInPermissionsWhyLeftOut.addVariant(to, FlatInPermissionsWhyLeftOutVariant.NotPossible)
            FlatInPermissionsWhyLeftOut.endInPermissionsWhyLeftOut(to)
        }
    }

    fun inPermissionsSheetState(from: SheetStateOfPermissions): Int = when (from) {
        SheetStateOfPermissions.Ready -> {
            FlatInPermissionsSheetState.startInPermissionsSheetState(to)
            FlatInPermissionsSheetState.addVariant(to, FlatInPermissionsSheetStateVariant.Ready)
            FlatInPermissionsSheetState.endInPermissionsSheetState(to)
        }
        SheetStateOfPermissions.Signing -> {
            FlatInPermissionsSheetState.startInPermissionsSheetState(to)
            FlatInPermissionsSheetState.addVariant(to, FlatInPermissionsSheetStateVariant.Signing)
            FlatInPermissionsSheetState.endInPermissionsSheetState(to)
        }
        is SheetStateOfPermissions.NotSigned -> {
            val notSigned = inPermissionsNotSigned(from.notSigned)
            FlatInPermissionsSheetState.startInPermissionsSheetState(to)
            FlatInPermissionsSheetState.addVariant(to, FlatInPermissionsSheetStateVariant.NotSigned)
            FlatInPermissionsSheetState.addNotSigned(to, notSigned)
            FlatInPermissionsSheetState.endInPermissionsSheetState(to)
        }
    }

    fun inPermissionsNotSigned(from: NotSignedOfPermissions): Int = when (from) {
        NotSignedOfPermissions.NotVerified -> {
            FlatInPermissionsNotSigned.startInPermissionsNotSigned(to)
            FlatInPermissionsNotSigned.addVariant(to, FlatInPermissionsNotSignedVariant.NotVerified)
            FlatInPermissionsNotSigned.endInPermissionsNotSigned(to)
        }
        is NotSignedOfPermissions.Time -> {
            FlatInPermissionsNotSigned.startInPermissionsNotSigned(to)
            FlatInPermissionsNotSigned.addVariant(to, FlatInPermissionsNotSignedVariant.Time)
            FlatInPermissionsNotSigned.addTimeState(to, from.timeState.ordinal)
            FlatInPermissionsNotSigned.endInPermissionsNotSigned(to)
        }
        NotSignedOfPermissions.NotPossible -> {
            FlatInPermissionsNotSigned.startInPermissionsNotSigned(to)
            FlatInPermissionsNotSigned.addVariant(to, FlatInPermissionsNotSignedVariant.NotPossible)
            FlatInPermissionsNotSigned.endInPermissionsNotSigned(to)
        }
    }
}
